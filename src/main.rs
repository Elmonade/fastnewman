use std::path::PathBuf;

mod fast_newman;
mod input;

fn main() {
    let edge_list = input::read(PathBuf::from("data/karate.edgelist"));
    let (q, communities) = fast_newman::extract(2, edge_list);
    println!("\nQ: {q}\n");
    communities
        .iter()
        .for_each(|comm| println!("({:?}) ", comm));
}
