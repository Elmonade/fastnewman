use std::{collections::HashMap, fs, path::PathBuf};

#[derive(Debug)]
pub struct EdgeList {
    pub nodes: HashMap<usize, Node>,
}

impl EdgeList {
    fn new() -> Self {
        EdgeList {
            nodes: HashMap::new(),
        }
    }

    fn add_edge(&mut self, node_origin: usize, edge: usize) {
        match self.nodes.get_mut(&node_origin) {
            Some(node) => node.add(edge),
            None => {
                let _ = self.nodes.insert(node_origin, Node::new(node_origin, edge));
            }
        }
    }

    pub fn nodes(&self) -> &HashMap<usize, Node> {
        &self.nodes
    }
}

#[derive(Debug)]
pub struct Node {
    pub _origin: usize,
    pub edges: Vec<usize>,
}

impl Node {
    fn new(_origin: usize, dest: usize) -> Self {
        let mut edges = Vec::new();
        edges.push(dest);
        Node { _origin, edges }
    }

    fn add(&mut self, edge: usize) {
        self.edges.push(edge);
    }
}

pub fn read(path: PathBuf) -> EdgeList {
    let mut edge_list = EdgeList::new();
    match fs::read_to_string(&path) {
        Ok(content) => {
            for line in content.lines() {
                let origin: Vec<&str> = line.split_whitespace().collect();
                let origin_number: usize = origin[0].parse().unwrap();
                let dest_number: usize = origin[1].parse().unwrap();
                // Add edge in both directions for undirected graph
                edge_list.add_edge(origin_number, dest_number);
                edge_list.add_edge(dest_number, origin_number);
            }
        }
        Err(e) => eprintln!("Cannot read file {:?}: {}", path, e),
    }
    edge_list
}
