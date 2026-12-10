use std::path::{Path, PathBuf};

pub type NodeId = usize;

struct Node {
    path: PathBuf,
    parent: Option<NodeId>,
    children: Vec<NodeId>,
    loaded: bool,
}

impl Node {
    pub fn new(path: PathBuf, parent: Option<NodeId>) -> Self {
        Self { path, parent, children: Vec::new(), loaded: false }
    }

    pub fn add_child(&mut self, id: NodeId) {
        self.children.push(id);
    }

    pub fn path(&self) -> &Path {
        &self.path
    }
}

