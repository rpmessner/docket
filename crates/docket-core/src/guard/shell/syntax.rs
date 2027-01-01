mod pipe;

use super::{Batch, COMPUTED, COMPUTED_SINGLE, invocation, limit};
use rable::{ListOperator, Node, NodeKind as Kind};
use std::path::{Path, PathBuf};

pub(super) fn inspect(
    source: &str,
    cwd: &mut PathBuf,
    depth: usize,
    batch: &mut Batch,
) -> Result<(), String> {
    limit(depth)?;
    let nodes = rable::parse(source, false)
        .map_err(|err| format!("could not parse shell command for guard checks: {err}"))?;
    let executable = nodes
        .iter()
        .filter(|node| !matches!(node.kind, Kind::Comment { .. } | Kind::Empty));
    let mut executable = executable.peekable();
    while let Some(node) = executable.next() {
        if executable.peek().is_some() {
            batch.checkout_boundary(|batch| visit(node, cwd, depth, batch))?;
        } else {
            visit(node, cwd, depth, batch)?;
        }
    }
    Ok(())
}

fn visit(node: &Node, cwd: &mut PathBuf, depth: usize, batch: &mut Batch) -> Result<(), String> {
    limit(depth)?;
    let depth = depth.saturating_add(1);
    if let Kind::Command {
        assignments,
        words,
        redirects,
    } = &node.kind
    {
        for assignment in assignments {
            if let Kind::Word { value, .. } = &assignment.kind
                && super::changes_git_env(value)
            {
                batch.unchecked_mutation();
            }
        }
        isolated(assignments.iter().chain(redirects), cwd, depth, batch)?;
        let args = literal_words(words, cwd, depth, batch)?;
        if let Some((name, args)) = args.split_first() {
            shell_stdin(name, args, redirects, cwd, depth, batch)?;
            invocation(
                name,
                &args.iter().map(String::as_str).collect::<Vec<_>>(),
                cwd,
                depth,
                batch,
            )?;
        }
    } else if let Kind::List { items } = &node.kind {
        visit_list(items, cwd, depth, batch)?;
    } else if let Kind::BraceGroup { body, redirects } = &node.kind {
        isolated(redirects, cwd, depth, batch)?;
        visit(body, cwd, depth, batch)?;
    } else if let Kind::Pipeline { commands, .. } = &node.kind {
        pipe::check(commands, cwd, depth, batch)?;
        batch.checkout_boundary(|batch| isolated(commands, cwd, depth, batch))?;
    } else if let Kind::Redirect { op, target, .. } = &node.kind {
        if op.contains('>') && !nonmutating_output(op, target) {
            batch.unchecked_mutation();
        }
        isolated([target.as_ref()], cwd, depth, batch)?;
    } else if let Kind::Subshell { body, redirects } = &node.kind {
        isolated(redirects.iter().chain([body.as_ref()]), cwd, depth, batch)?;
    } else {
        batch.checkout_boundary(|batch| scoped_children(&node.kind, cwd, depth, batch))?;
    }
    Ok(())
}

fn nonmutating_output(op: &str, target: &Node) -> bool {
    let Kind::Word { value, parts, .. } = &target.kind else {
        return false;
    };
    if op == ">&"
        && (value == "-" || (!value.is_empty() && value.bytes().all(|byte| byte.is_ascii_digit())))
    {
        return true;
    }
    parts
        .iter()
        .all(|part| matches!(part.kind, Kind::WordLiteral { .. }))
        && matches!(shlex::split(value).as_deref(), Some([path]) if path == docket_platform::checkout::NULL_DEVICE)
}

fn visit_list(
    items: &[rable::ListItem],
    cwd: &mut PathBuf,
    depth: usize,
    batch: &mut Batch,
) -> Result<(), String> {
    let mut walk = |batch: &mut Batch| {
        for item in items {
            if item.operator == Some(ListOperator::Background) {
                visit(&item.command, &mut cwd.clone(), depth, batch)?;
            } else {
                visit(&item.command, cwd, depth, batch)?;
            }
        }
        Ok(())
    };
    // With && only, reaching Git implies that the preceding cd succeeded.
    if items.iter().any(|item| {
        matches!(
            item.operator,
            Some(ListOperator::Or | ListOperator::Semi | ListOperator::Background)
        )
    }) {
        batch.checkout_boundary(walk)
    } else {
        walk(batch)
    }
}

fn isolated<'a>(
    nodes: impl IntoIterator<Item = &'a Node>,
    cwd: &Path,
    depth: usize,
    batch: &mut Batch,
) -> Result<(), String> {
    for node in nodes {
        visit(node, &mut cwd.to_owned(), depth, batch)?;
    }
    Ok(())
}

fn branch_children(kind: &Kind, cwd: &Path, depth: usize, batch: &mut Batch) -> Result<(), String> {
    if let Kind::If {
        condition,
        then_body,
        else_body,
        redirects,
    } = kind
    {
        isolated(redirects, cwd, depth, batch)?;
        let mut branch = cwd.to_owned();
        visit(condition, &mut branch, depth, batch)?;
        isolated(
            [then_body.as_ref()].into_iter().chain(else_body.as_deref()),
            &branch,
            depth,
            batch,
        )
    } else if let Kind::While {
        condition,
        body,
        redirects,
    }
    | Kind::Until {
        condition,
        body,
        redirects,
    } = kind
    {
        isolated(redirects, cwd, depth, batch)?;
        let mut branch = cwd.to_owned();
        visit(condition, &mut branch, depth, batch)?;
        visit(body, &mut branch, depth, batch)
    } else if let Kind::For {
        words,
        body,
        redirects,
        ..
    }
    | Kind::Select {
        words,
        body,
        redirects,
        ..
    } = kind
    {
        isolated(
            redirects
                .iter()
                .chain(words.iter().flatten())
                .chain([body.as_ref()]),
            cwd,
            depth,
            batch,
        )
    } else if let Kind::Case {
        word,
        patterns,
        redirects,
    } = kind
    {
        let branches = patterns
            .iter()
            .flat_map(|branch| branch.patterns.iter().chain(branch.body.iter()));
        isolated(
            redirects.iter().chain([word.as_ref()]).chain(branches),
            cwd,
            depth,
            batch,
        )
    } else {
        Ok(())
    }
}

fn scoped_children(kind: &Kind, cwd: &Path, depth: usize, batch: &mut Batch) -> Result<(), String> {
    match kind {
        Kind::If { .. }
        | Kind::While { .. }
        | Kind::Until { .. }
        | Kind::For { .. }
        | Kind::Select { .. }
        | Kind::Case { .. } => branch_children(kind, cwd, depth, batch),
        Kind::ForArith {
            body, redirects, ..
        }
        | Kind::ConditionalExpr { body, redirects } => {
            isolated(redirects.iter().chain([body.as_ref()]), cwd, depth, batch)
        }
        Kind::Array { elements: commands }
        | Kind::Word {
            parts: commands, ..
        }
        | Kind::ArithConcat { parts: commands } => isolated(commands, cwd, depth, batch),
        Kind::Function { body: command, .. }
        | Kind::Coproc { command, .. }
        | Kind::CommandSubstitution { command, .. }
        | Kind::ProcessSubstitution { command, .. }
        | Kind::Time {
            pipeline: command, ..
        }
        | Kind::Negation { pipeline: command }
        | Kind::CondNot { operand: command }
        | Kind::CondParen { inner: command }
        | Kind::UnaryTest {
            operand: command, ..
        }
        | Kind::ArithUnaryOp {
            operand: command, ..
        }
        | Kind::ArithPreIncr { operand: command }
        | Kind::ArithPostIncr { operand: command }
        | Kind::ArithPreDecr { operand: command }
        | Kind::ArithPostDecr { operand: command }
        | Kind::ArithSubscript { index: command, .. } => {
            isolated([command.as_ref()], cwd, depth, batch)
        }
        Kind::BinaryTest { left, right, .. }
        | Kind::CondAnd { left, right }
        | Kind::CondOr { left, right }
        | Kind::ArithBinaryOp { left, right, .. }
        | Kind::ArithComma { left, right }
        | Kind::ArithAssign {
            target: left,
            value: right,
            ..
        } => isolated([left.as_ref(), right.as_ref()], cwd, depth, batch),
        Kind::ArithmeticExpansion { expression } => {
            isolated(expression.as_deref(), cwd, depth, batch)
        }
        Kind::ArithmeticCommand {
            expression,
            redirects,
            ..
        } => isolated(
            redirects.iter().chain(expression.as_deref()),
            cwd,
            depth,
            batch,
        ),
        Kind::ArithTernary {
            condition,
            if_true,
            if_false,
        } => isolated(
            [condition.as_ref()]
                .into_iter()
                .chain(if_true.as_deref())
                .chain(if_false.as_deref()),
            cwd,
            depth,
            batch,
        ),
        Kind::Command { .. }
        | Kind::List { .. }
        | Kind::BraceGroup { .. }
        | Kind::Pipeline { .. }
        | Kind::Subshell { .. }
        | Kind::Redirect { .. }
        | Kind::WordLiteral { .. }
        | Kind::HereDoc { .. }
        | Kind::ParamExpansion { .. }
        | Kind::ParamLength { .. }
        | Kind::ParamIndirect { .. }
        | Kind::AnsiCQuote { .. }
        | Kind::LocaleString { .. }
        | Kind::BraceExpansion { .. }
        | Kind::ArithNumber { .. }
        | Kind::ArithVar { .. }
        | Kind::ArithEmpty
        | Kind::ArithEscape { .. }
        | Kind::ArithDeprecated { .. }
        | Kind::CondTerm { .. }
        | Kind::Empty
        | Kind::Comment { .. } => Ok(()),
    }
}

fn literal_words(
    words: &[Node],
    cwd: &Path,
    depth: usize,
    batch: &mut Batch,
) -> Result<Vec<String>, String> {
    words
        .iter()
        .map(|word| literal(word, cwd, depth, batch))
        .collect()
}

fn literal(word: &Node, cwd: &Path, depth: usize, batch: &mut Batch) -> Result<String, String> {
    visit(word, &mut cwd.to_owned(), depth, batch)?;
    let Kind::Word { parts, value, .. } = &word.kind else {
        return Ok(COMPUTED.to_string());
    };
    // Rable separates expansions but keeps the original quotes in literal pieces.
    let mut quoted = String::new();
    let mut quote = None;
    let mut may_expand_paths = false;
    for part in parts {
        if let Kind::WordLiteral { value } = &part.kind {
            may_expand_paths |= scan_literal(value, &mut quote);
            quoted.push_str(value);
        } else if let Kind::AnsiCQuote { decoded, .. } = &part.kind {
            quoted.push_str(&shlex::try_quote(decoded).map_err(|err| err.to_string())?);
        } else if quote == Some('"') && scalar_expansion(&part.kind) {
            quoted.push(COMPUTED_SINGLE);
        } else {
            quoted.push(COMPUTED);
        }
    }
    if may_expand_paths {
        quoted = quoted.replace(COMPUTED_SINGLE, "\0");
    }
    match shlex::split(&quoted).as_deref() {
        Some([decoded]) => Ok(resolve_tilde(value, decoded)),
        Some([]) if quoted.is_empty() => Ok(String::new()),
        _ => Err("could not resolve a shell word for guard checks".into()),
    }
}

fn scalar_expansion(kind: &Kind) -> bool {
    matches!(kind, Kind::CommandSubstitution { .. })
        // Simple quoted parameters are scalar; $@ and array expansions are not.
        || matches!(kind, Kind::ParamExpansion { param, op: None, arg: None }
            if !param.is_empty() && param.bytes().all(|byte| byte.is_ascii_alphanumeric() || byte == b'_'))
}

fn scan_literal(text: &str, quote: &mut Option<char>) -> bool {
    let mut chars = text.chars();
    let mut may_expand_paths = false;
    while let Some(ch) = chars.next() {
        match ch {
            '\\' if *quote != Some('\'') => {
                chars.next();
            }
            '\'' | '"' if quote.is_none() => *quote = Some(ch),
            _ if *quote == Some(ch) => *quote = None,
            '*' | '?' | '[' | '{' if quote.is_none() => may_expand_paths = true,
            _ => {}
        }
    }
    may_expand_paths
}

fn resolve_tilde(raw: &str, decoded: &str) -> String {
    let prefix = raw.split_once('/').map_or(raw, |(prefix, _)| prefix);
    // Shells expand only an unquoted tilde prefix, not a quoted or escaped literal.
    if !prefix.starts_with('~') || prefix.contains(['\'', '"', '\\']) {
        return decoded.to_owned();
    }
    if prefix == "~" {
        let expanded = docket_platform::expand_home(PathBuf::from(decoded));
        if expanded.is_absolute()
            && let Some(path) = expanded.to_str()
        {
            return path.to_owned();
        }
    }
    // Other users' homes and directory-stack expansions aren't available to the hook.
    COMPUTED.to_string()
}

fn reads_shell_stdin(name: &str, args: &[String]) -> bool {
    Path::new(name)
        .file_name()
        .and_then(|part| part.to_str())
        .is_some_and(|name| matches!(name, "sh" | "bash" | "dash" | "ksh" | "zsh"))
        && args.iter().all(|arg| {
            matches!(arg.as_str(), "-" | "--" | "--noprofile" | "--norc")
                || (arg.starts_with('-') && !arg.starts_with("--") && !super::short(arg, 'c'))
        })
}

fn shell_stdin(
    name: &str,
    args: &[String],
    redirects: &[Node],
    cwd: &Path,
    depth: usize,
    batch: &mut Batch,
) -> Result<(), String> {
    if !reads_shell_stdin(name, args) {
        return Ok(());
    }
    for redirect in redirects {
        if let Kind::HereDoc { fd, content, .. } = &redirect.kind
            && *fd <= 0
        {
            super::inline(content, cwd, depth, batch)?;
        } else if let Kind::Redirect { fd, op, target, .. } = &redirect.kind
            && *fd <= 0
            && op == "<<<"
        {
            super::inline(&literal(target, cwd, depth, batch)?, cwd, depth, batch)?;
        }
    }
    Ok(())
}
