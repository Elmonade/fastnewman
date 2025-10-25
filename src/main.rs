use std::path::PathBuf;

mod input;
mod fast_newman;

fn main() {
    let edge_list = input::read(PathBuf:: from("data/karate.edgelist"));
    fast_newman::extract(2, edge_list);
}
