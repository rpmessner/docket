use super::{Repository, RepositoryError, invalid};
use crate::{Role, backlog::KeepReceipt, repository::store, ticket::GoMark};

impl Repository {
    /// Record an owner decision without changing ticket bytes or granting Go.
    /// # Errors
    /// Refuses missing authority, stale rows and store errors.
    pub fn keep_backlog(
        &mut self,
        id: &str,
        role: Option<Role>,
    ) -> Result<KeepReceipt, RepositoryError> {
        store::owner(&self.root, role)?;
        let root = self.root.clone();
        Self::with_store(&root, |dir| {
            let current = Self::load_snapshot(&root, None, Some(dir))?;
            if self.get(id) != current.get(id)
                || !current.get(id).is_some_and(|t| current.needs_decision(t))
            {
                return Err(invalid(&root, "Decision changed. Review the ticket."));
            }
            let mark = GoMark {
                by: crate::ticket::Source::Owner,
                request: None,
                at: jiff::Timestamp::now().to_string(),
            };
            let path = dir.join(crate::store_paths::KEPT).join(id);
            store::save(&path, &store::encode(&path, &mark)?)?;
            self.kept.insert(id.to_owned(), mark.clone());
            Ok(KeepReceipt {
                root: root.clone(),
                id: id.to_owned(),
                mark,
            })
        })
    }

    /// # Errors
    /// Refuses a different checkout, missing authority, replaced decisions or store errors.
    pub fn undo_keep(
        &mut self,
        saved: &KeepReceipt,
        role: Option<Role>,
    ) -> Result<(), RepositoryError> {
        store::owner(&self.root, role)?;
        let root = self.root.clone();
        Self::with_store(&root, |dir| {
            let current = Self::load_snapshot(&root, None, Some(dir))?;
            let id = &saved.id;
            if root != saved.root
                || current.kept.get(id) != Some(&saved.mark)
                || !current
                    .get(id)
                    .is_some_and(|t| t.is_backlogged() && !crate::backlog::decided(t))
            {
                return Err(invalid(&root, "Decision changed. Review the ticket."));
            }
            store::remove(&dir.join(crate::store_paths::KEPT).join(id))?;
            self.kept.remove(id);
            Ok(())
        })
    }
}
