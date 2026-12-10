use std::path::{Path, PathBuf};

pub type NodeId = usize;

pub struct Node {
    path: PathBuf,
    parent: Option<NodeId>,
    children: Vec<NodeId>,
    loaded: bool,
}

impl Node {
    pub fn new(path: PathBuf, parent: Option<NodeId>) -> Self {
        Self { path, parent, children: Vec::new(), loaded: false }
    }

    pub fn path(&self) -> &Path { &self.path }
    pub fn parent(&self) -> Option<NodeId> { self.parent }
    pub fn children(&self) -> &[NodeId] { &self.children }
    pub fn is_loaded(&self) -> bool { self.loaded }

    pub fn add_child(&mut self, id: NodeId) { self.children.push(id); }
    pub fn mark_loaded(&mut self) { self.loaded = true; }
}

