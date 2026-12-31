use super::{COMPUTED, invocation, limit};
use rable::{ListOperator, Node, NodeKind as Kind};
use std::path::{Path, PathBuf};

pub(super) fn inspect(source: &str, cwd: &mut PathBuf, depth: usize) -> Result<(), String> {
    limit(depth)?;
    let nodes = rable::parse(source, false)
        .map_err(|err| format!("could not parse shell command for guard checks: {err}"))?;
    for node in &nodes {
        visit(node, cwd, depth)?;
    }
    Ok(())
}

fn visit(node: &Node, cwd: &mut PathBuf, depth: usize) -> Result<(), String> {
    limit(depth)?;
    let depth = depth.saturating_add(1);
    if let Kind::Command {
        assignments,
        words,
        redirects,
    } = &node.kind
    {
        isolated(assignments.iter().chain(redirects), cwd, depth)?;
        let args = words
            .iter()
            .map(|word| literal(word, cwd, depth))
            .collect::<Result<Vec<_>, _>>()?;
        if let Some((name, args)) = args.split_first() {
            shell_stdin(name, args, redirects, cwd, depth)?;
            invocation(
                name,
                &args.iter().map(String::as_str).collect::<Vec<_>>(),
                cwd,
                depth,
            )?;
        }
    } else if let Kind::List { items } = &node.kind {
        for item in items {
            if item.operator == Some(ListOperator::Background) {
                visit(&item.command, &mut cwd.clone(), depth)?;
            } else {
                visit(&item.command, cwd, depth)?;
            }
        }
    } else if let Kind::BraceGroup { body, redirects } = &node.kind {
        isolated(redirects, cwd, depth)?;
        visit(body, cwd, depth)?;
    } else {
        scoped_children(&node.kind, cwd, depth)?;
    }
    Ok(())
}

fn isolated<'a>(
    nodes: impl IntoIterator<Item = &'a Node>,
    cwd: &Path,
    depth: usize,
) -> Result<(), String> {
    for node in nodes {
        visit(node, &mut cwd.to_owned(), depth)?;
    }
    Ok(())
}

fn branch_children(kind: &Kind, cwd: &Path, depth: usize) -> Result<(), String> {
    if let Kind::If {
        condition,
        then_body,
        else_body,
        redirects,
    } = kind
    {
        isolated(redirects, cwd, depth)?;
        let mut branch = cwd.to_owned();
        visit(condition, &mut branch, depth)?;
        isolated(
            [then_body.as_ref()].into_iter().chain(else_body.as_deref()),
            &branch,
            depth,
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
        isolated(redirects, cwd, depth)?;
        let mut branch = cwd.to_owned();
        visit(condition, &mut branch, depth)?;
        visit(body, &mut branch, depth)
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
        )
    } else {
        Ok(())
    }
}

fn scoped_children(kind: &Kind, cwd: &Path, depth: usize) -> Result<(), String> {
    let one = |node: &Node| isolated([node], cwd, depth);
    match kind {
        Kind::If { .. }
        | Kind::While { .. }
        | Kind::Until { .. }
        | Kind::For { .. }
        | Kind::Select { .. }
        | Kind::Case { .. } => branch_children(kind, cwd, depth),
        Kind::Subshell { body, redirects }
        | Kind::ForArith {
            body, redirects, ..
        }
        | Kind::ConditionalExpr { body, redirects } => {
            isolated(redirects.iter().chain([body.as_ref()]), cwd, depth)
        }
        Kind::Pipeline { commands, .. }
        | Kind::Array { elements: commands }
        | Kind::Word {
            parts: commands, ..
        }
        | Kind::ArithConcat { parts: commands } => isolated(commands, cwd, depth),
        Kind::Redirect {
            target: command, ..
        }
        | Kind::Function { body: command, .. }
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
        | Kind::ArithSubscript { index: command, .. } => one(command),
        Kind::BinaryTest { left, right, .. }
        | Kind::CondAnd { left, right }
        | Kind::CondOr { left, right }
        | Kind::ArithBinaryOp { left, right, .. }
        | Kind::ArithComma { left, right }
        | Kind::ArithAssign {
            target: left,
            value: right,
            ..
        } => isolated([left.as_ref(), right.as_ref()], cwd, depth),
        Kind::ArithmeticExpansion { expression } => isolated(expression.as_deref(), cwd, depth),
        Kind::ArithmeticCommand {
            expression,
            redirects,
            ..
        } => isolated(redirects.iter().chain(expression.as_deref()), cwd, depth),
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
        ),
        Kind::Command { .. }
        | Kind::List { .. }
        | Kind::BraceGroup { .. }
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

fn literal(word: &Node, cwd: &Path, depth: usize) -> Result<String, String> {
    visit(word, &mut cwd.to_owned(), depth)?;
    let Kind::Word { parts, .. } = &word.kind else {
        return Ok(COMPUTED.to_string());
    };
    // Rable separates expansions but keeps the original quotes in literal pieces.
    let mut quoted = String::new();
    for part in parts {
        if let Kind::WordLiteral { value } = &part.kind {
            quoted.push_str(value);
        } else if let Kind::AnsiCQuote { decoded, .. } = &part.kind {
            quoted.push_str(&shlex::try_quote(decoded).map_err(|err| err.to_string())?);
        } else {
            quoted.push(COMPUTED);
        }
    }
    match shlex::split(&quoted).as_deref() {
        Some([value]) => Ok(value.clone()),
        Some([]) if quoted.is_empty() => Ok(String::new()),
        _ => Err("could not resolve a shell word for guard checks".into()),
    }
}

fn shell_stdin(
    name: &str,
    args: &[String],
    redirects: &[Node],
    cwd: &Path,
    depth: usize,
) -> Result<(), String> {
    if !Path::new(name)
        .file_name()
        .and_then(|part| part.to_str())
        .is_some_and(|name| matches!(name, "sh" | "bash" | "dash" | "ksh" | "zsh"))
        || !(args.is_empty() || matches!(args, [arg] if arg == "-s"))
    {
        return Ok(());
    }
    for redirect in redirects {
        if let Kind::HereDoc { fd, content, .. } = &redirect.kind
            && *fd <= 0
        {
            super::inline(content, cwd, depth)?;
        } else if let Kind::Redirect { fd, op, target, .. } = &redirect.kind
            && *fd <= 0
            && op == "<<<"
        {
            super::inline(&literal(target, cwd, depth)?, cwd, depth)?;
        }
    }
    Ok(())
}
