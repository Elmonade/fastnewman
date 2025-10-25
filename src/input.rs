use std::{fs, path::PathBuf};

#[derive(Debug)]
pub struct EdgeList {
    nodes: Vec<Node>,
}

impl EdgeList {
    fn new() -> Self {
        EdgeList { nodes: Vec::new() }
    }

    fn add_edge(&mut self, node_origin: usize, edge: usize) {
        let mut is_found = false;
        self.nodes.iter_mut().for_each(|node| {
            if node.origin == node_origin {
                node.add(edge);
                is_found = true;
            }
        });
        if !is_found {
            self.nodes.push(Node::new(node_origin, edge));
        }
    }
}

#[derive(Debug)]
struct Node {
    origin: usize,
    edges: Vec<usize>,
}

impl Node {
    fn new(origin: usize, dest: usize) -> Self {
        let mut edges = Vec::new();
        edges.push(dest);
        Node { origin, edges }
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
                let origin: Vec<&str> = line.split(" ").collect();
                let origin_number: usize = origin[0].parse().unwrap();
                let dest_number: usize = origin[1].parse().unwrap();
                edge_list.add_edge(origin_number, dest_number);
            }
        }
        Err(e) => eprintln!("Cannot read file {:?}: {}", path, e),
    }

    edge_list
}
