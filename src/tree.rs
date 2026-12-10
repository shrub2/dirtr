use std::path::PathBuf;

use crate::node::Node;

pub struct Tree {
    nodes: Vec<Node>,
}

impl Tree {
    pub fn new(root_path: PathBuf) -> Self {
        Self { nodes: vec![Node::new(root_path, None)] }
    }
}

