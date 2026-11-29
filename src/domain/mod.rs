#![allow(dead_code)]

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct PageId(u64);

impl PageId {
    pub const fn new(id: u64) -> Self {
        Self(id)
    }

    pub const fn value(self) -> u64 {
        self.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DomainError {
    EmptyTitle,
    SelfParent,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Page {
    id: PageId,
    title: String,
    parent_id: Option<PageId>,
    sort_order: u32,
    trashed: bool,
}

impl Page {
    pub fn new(
        id: PageId,
        title: &str,
        parent_id: Option<PageId>,
        sort_order: u32,
    ) -> Result<Self, DomainError> {
        let normalized = title.trim();

        if normalized.is_empty() {
            return Err(DomainError::EmptyTitle);
        }

        if parent_id == Some(id) {
            return Err(DomainError::SelfParent);
        }

        Ok(Self {
            id,
            title: normalized.to_owned(),
            parent_id,
            sort_order,
            trashed: false,
        })
    }

    pub const fn id(&self) -> PageId {
        self.id
    }

    pub fn title(&self) -> &str {
        &self.title
    }

    pub const fn parent_id(&self) -> Option<PageId> {
        self.parent_id
    }

    pub const fn sort_order(&self) -> u32 {
        self.sort_order
    }

    pub const fn is_trashed(&self) -> bool {
        self.trashed
    }

    pub const fn is_root(&self) -> bool {
        self.parent_id.is_none()
    }
}

#[cfg(test)]
mod tests {
    use super::{DomainError, Page, PageId};

    #[test]
    fn creates_valid_root_page() {
        let page = Page::new(PageId::new(1), "  Inicio  ", None, 0).expect("valid root page");

        assert_eq!(page.id(), PageId::new(1));
        assert_eq!(page.title(), "Inicio");
        assert_eq!(page.parent_id(), None);
        assert_eq!(page.sort_order(), 0);
        assert!(!page.is_trashed());
        assert!(page.is_root());
    }

    #[test]
    fn creates_valid_subpage() {
        let parent = PageId::new(1);
        let page = Page::new(PageId::new(2), "Subpagina", Some(parent), 1).expect("valid subpage");

        assert_eq!(page.id(), PageId::new(2));
        assert_eq!(page.parent_id(), Some(parent));
        assert!(!page.is_root());
    }

    #[test]
    fn rejects_empty_and_whitespace_titles() {
        assert_eq!(
            Page::new(PageId::new(1), "", None, 0),
            Err(DomainError::EmptyTitle)
        );
        assert_eq!(
            Page::new(PageId::new(2), "   ", None, 0),
            Err(DomainError::EmptyTitle)
        );
    }

    #[test]
    fn rejects_self_parent() {
        let id = PageId::new(10);

        assert_eq!(
            Page::new(id, "Invalida", Some(id), 0),
            Err(DomainError::SelfParent)
        );
    }

    #[test]
    fn checks_page_id_equality() {
        assert_eq!(PageId::new(1), PageId::new(1));
        assert_ne!(PageId::new(1), PageId::new(2));
    }
}
