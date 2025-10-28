use std::collections::HashMap;

use crate::input::EdgeList;

#[derive(Debug)]
struct Community {
    storage: HashMap<usize, Node>,
}

#[derive(Debug)]
struct Node {
    degree: usize,
    community: Vec<usize>,
}

impl Community {
    fn new(capacity: usize, mut list: EdgeList) -> Self {
        let mut storage: HashMap<usize, Node> = HashMap::with_capacity(capacity);
        list.nodes.iter_mut().for_each(|(key, value)| {
            storage.insert(
                *key,
                Node {
                    degree: value.edges.len(),
                    community: vec![*key],
                },
            );
        });

        Community { storage }
    }
}

pub fn extract(size: usize, list: EdgeList) -> (f64, Vec<Vec<usize>>) {
    let degree_sum: HashMap<usize, usize> = HashMap::new();

    let n = list.nodes().len();
    let total_edges: usize = list.nodes().values().map(|node| node.edges.len()).sum();
    let m = total_edges / 2;

    let comm = Community::new(n, list);
    println!("{:?}", comm);
    comm.storage.iter().for_each(|(key, value)|{
        match degree_sum.get(key) {
            Some(vaue) => value,
            None => todo!(),
        }
    });

    // TODO: Calculate initial degree for each node
    // - Create a HashMap or Vec to store k_i (degree) for each node i
    // - k_i = number of edges connected to node i
    // - Get this from list._nodes() and count edges for each node
    // - Store degree sum for each community (initially equals node degree)

    // TODO: Initialize the modularity matrix (ΔQ values)
    // - For each pair of CONNECTED communities (i, j), calculate the change in modularity if merged
    // - ΔQ_ij = (e_ij - a_i * a_j)
    //   where e_ij = number of edges between communities i and j divided by 2m
    //   and a_i = sum of degrees in community i divided by 2m
    // - Store in a data structure (e.g., HashMap, BTreeMap, or max-heap for efficiency)
    // - IMPORTANT: Only store ΔQ for pairs that have edges between them (sparse representation)

    // TODO: Initialize modularity Q = 0
    // - At the start (all nodes in separate communities), Q = 0
    // - We'll update this incrementally as we merge

    // ========== STEP 2: Main Loop - Merge Until Target Size Reached ==========
    //
    // TODO: Create a loop that continues until we have exactly 'size' communities
    // while current_number_of_communities > size:

    // TODO: Find the pair of communities (i, j) with maximum ΔQ
    // - Search through all stored ΔQ values
    // - Find the pair with the largest ΔQ value (greedy choice)
    // - Note: We always merge, even if ΔQ is negative (to reach target size)
    // - Store the indices of communities to merge: (comm_i, comm_j)

    // TODO: Merge communities i and j
    // - Combine the two community vectors: communities[i].extend(communities[j])
    // - Update the node_to_community mapping for all nodes in community j
    // - Remove community j from the communities list
    // - Decrement the current_number_of_communities counter

    // TODO: Update modularity score
    // - Add the ΔQ value to the current modularity
    // - Keep track of: current_modularity += delta_q
    // - This gives us the modularity at each step

    // TODO: Update ΔQ matrix for the merged community
    // - For the newly merged community, recalculate ΔQ with all other communities k
    // - Remove all old ΔQ values involving communities i or j
    // - Calculate new ΔQ values for (merged_community, k) for all k
    // - Update the degree sum for the merged community: degree_sum[i] += degree_sum[j]
    //
    // New ΔQ calculation after merge:
    // - Count edges between merged community and community k
    // - Apply formula: ΔQ = (edges_between / m) - (degree_sum_merged * degree_sum_k) / (2*m*m)

    // end while loop (stops when current_number_of_communities == size)

    // ========== STEP 3: Return Results ==========
    //
    // TODO: Return the final result
    // - Return (current_modularity, communities)
    // - current_modularity is the final modularity score (f64)
    // - communities is Vec<Vec<usize>> where each inner Vec contains node IDs in that community
    // - Should have exactly 'size' communities in the result

    // ========== KEY FORMULAS ==========
    //
    // Modularity Q = Σ(e_ii - a_i²)
    // where:
    // - e_ii = fraction of edges within community i (divided by 2m)
    // - a_i = fraction of all edge endpoints in community i (sum of degrees / 2m)
    //
    // Change in modularity when merging communities i and j:
    // ΔQ = 2 * (e_ij - a_i * a_j)
    // where:
    // - e_ij = edges between communities i and j divided by 2m
    // - a_i = degree_sum_i / (2m)
    // - a_j = degree_sum_j / (2m)
    //
    // This can be computed as:
    // ΔQ_ij = (edges_between_i_j / m) - (degree_sum_i * degree_sum_j) / (2 * m * m)
    //
    // After simplification:
    // ΔQ_ij = (edges_between_i_j / m) - (degree_sum_i * degree_sum_j) / (2 * m²)

    // ========== IMPLEMENTATION DETAILS ==========
    //
    // Data structures needed:
    // 1. communities: Vec<Vec<usize>> - stores which nodes belong to each community
    // 2. node_to_community: HashMap<usize, usize> - maps node ID to community index
    // 3. degree_sum: Vec<usize> - stores sum of degrees for each community
    // 4. delta_q: HashMap<(usize, usize), f64> - stores ΔQ for each pair of communities
    //    OR use BinaryHeap with custom struct for efficient max finding
    //
    // Edge counting:
    // - For each node in community i, count how many edges go to nodes in community j
    // - This requires iterating through node.edges and checking node_to_community mapping
    todo!();
}
