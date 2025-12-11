use nalgebra::{Vector3, vector};
use std::collections::{HashSet, VecDeque};
use std::{collections::HashMap, num};

const FFT: usize = 0;
const DAC: usize = 1;
const BOTH: usize = 2;

type SpecificKnowledge = Vector3<u64>;

macro_rules! bytes_to_str {
    ($bytes:expr) => {
        std::str::from_utf8($bytes).unwrap()
    };
}

macro_rules! print_bytes {
    ($prefix:expr, $bytes:expr) => {
        let s = std::str::from_utf8($bytes).unwrap();
        println!("{}{}", $prefix, s);
    };
}

macro_rules! add_options {
    ($local:expr, $input:expr) => {
        match $local {
            None => $local = $input,
            Some(curr_val) => $local = Some($input.unwrap() + curr_val),
        }
    };
}

macro_rules! add_to_option {
    ($local:expr, $input:expr) => {
        match $local {
            None => $local = Some($input),
            Some(curr_val) => $local = Some($input + curr_val),
        }
    };
}

type NodeLabel = [u8; 3];

#[derive(Debug)]
pub struct Node {
    pub label: NodeLabel,
    pub children_labels: Vec<NodeLabel>,
    pub parent_labels: Vec<NodeLabel>,
    pub ways_to_get_here: Option<u64>,
    pub specific_knowledge: SpecificKnowledge,
    pub is_dac: bool,
    pub is_fft: bool,
}

pub struct Reactor {
    nodes: HashMap<NodeLabel, Node>,
    exploration_queue: VecDeque<NodeLabel>,
}

impl Node {
    pub fn new(input: &str) -> Self {
        let label: NodeLabel = Self::extract_node_label_from_str(input, 0);

        let num_of_children = input.len() / 4 - 1;
        let mut children_labels: Vec<NodeLabel> = Vec::with_capacity(num_of_children);
        for i in 0..num_of_children {
            children_labels.push(Self::extract_node_label_from_str(input, 5 + 4 * i));
        }
        Self {
            label,
            children_labels,
            parent_labels: Vec::new(),
            ways_to_get_here: None,
            specific_knowledge: vector![0, 0, 0],
            is_dac: false,
            is_fft: false,
        }
    }

    fn extract_node_label_from_str(input: &str, start: usize) -> NodeLabel {
        input.as_bytes()[start..(start + 3)].try_into().unwrap()
    }

    #[inline(always)]
    pub fn is_explored(&self) -> bool {
        self.ways_to_get_here.is_some()
    }

    #[inline(always)]
    pub fn is_not_explored(&self) -> bool {
        self.ways_to_get_here.is_none()
    }

    pub fn learn_about_parents(&mut self, mut specific_knowledge: SpecificKnowledge, ways: u64) {
        add_to_option!(self.ways_to_get_here, ways);

        if self.is_dac {
            specific_knowledge[BOTH] += specific_knowledge[FFT];
            specific_knowledge[DAC] += ways;
        } else if self.is_fft {
            specific_knowledge[BOTH] += specific_knowledge[DAC];
            specific_knowledge[FFT] += ways;
        }

        self.specific_knowledge += specific_knowledge;
    }
}

impl Reactor {
    pub fn new(input: &str, start: NodeLabel, end: NodeLabel) -> Self {
        let mut nodes: HashMap<NodeLabel, Node> = HashMap::new();
        let mut links: Vec<(NodeLabel, Vec<NodeLabel>)> = Vec::new();

        for line in input.lines() {
            let new_node = Node::new(line);

            let children_labels = new_node.children_labels.clone();
            let node_label = new_node.label;
            links.push((node_label, children_labels));

            nodes.insert(new_node.label, new_node);
        }

        // Insert a dummy out node
        nodes.insert(*b"out", Node::new("out: "));

        // Insert a dummy out node if needed
        nodes.entry(end).or_insert_with(|| {
            let mut dummy_node = Node::new("out: ");
            dummy_node.label = end;
            dummy_node
        });

        // Ensure every child knows their parents
        for (parent, children) in links {
            for child_label in children {
                nodes
                    .get_mut(&child_label)
                    .unwrap()
                    .parent_labels
                    .push(parent);
            }
        }

        // Starting node is the only one with a ways to get here value
        nodes.get_mut(&start).unwrap().ways_to_get_here = Some(1);

        if let Some(dac_node) = nodes.get_mut(b"dac") {
            dac_node.is_dac = true;
        }

        if let Some(fft_node) = nodes.get_mut(b"fft") {
            fft_node.is_fft = true;
        }

        // TODO: This constant reallocation is probably going to cost me
        let mut exploration_queue: VecDeque<NodeLabel> = VecDeque::new();
        exploration_queue.push_back(start);

        Self {
            nodes,
            exploration_queue,
        }
    }

    pub fn explore(&mut self) {
        let starting_clone = self.exploration_queue[0];
        let mut hash_set: HashSet<NodeLabel> = HashSet::new();
        hash_set.insert(starting_clone);

        while let Some(curr_node_label) = self.exploration_queue.pop_front() {
            hash_set.remove(&curr_node_label);
            let curr_node = self.nodes.get(&curr_node_label).unwrap();

            let parents = curr_node.parent_labels.clone();

            for parent in &parents {
                self.nodes.get_mut(parent).unwrap().ways_to_get_here = Some(0);
                let grandparents = self.nodes.get(parent).unwrap().parent_labels.clone();
                for grandparent in grandparents {
                    if !hash_set.contains(&grandparent) {
                        self.exploration_queue.push_back(grandparent);
                        hash_set.insert(grandparent);
                    }
                }
            }
        }

        self.exploration_queue.push_front(starting_clone);
        hash_set.insert(starting_clone);

        while let Some(curr_node_label) = self.exploration_queue.pop_front() {
            hash_set.remove(&curr_node_label);
            let curr_node = self.nodes.get(&curr_node_label).unwrap();

            for child in &curr_node.children_labels {
                if !hash_set.contains(child) {
                    self.exploration_queue.push_back(*child);
                    hash_set.insert(*child);
                }
            }

            // This node knows how many ways you can get there. Move on
            if curr_node.is_explored() {
                continue;
            }

            let mut curr_node_can_be_explored = true;
            let mut parent_knowledge_vec: Vec<(SpecificKnowledge, u64)> = vec![];

            for parent_node_label in &curr_node.parent_labels {
                let parent_node = self.nodes.get(parent_node_label).unwrap();
                if parent_node.is_not_explored() {
                    if !hash_set.contains(parent_node_label) {
                        self.exploration_queue.push_front(*parent_node_label);
                        hash_set.insert(*parent_node_label);
                    }
                    curr_node_can_be_explored = false;
                } else {
                    parent_knowledge_vec.push((
                        parent_node.specific_knowledge,
                        parent_node.ways_to_get_here.unwrap(),
                    ));
                }
            }

            if curr_node_can_be_explored {
                let curr_node = self.nodes.get_mut(&curr_node_label).unwrap();

                if parent_knowledge_vec.is_empty() {
                    curr_node.ways_to_get_here = Some(0);
                }

                for (parent_specific_knowledge, parent_ways) in parent_knowledge_vec.iter() {
                    curr_node.learn_about_parents(*parent_specific_knowledge, *parent_ways);
                }
            }
        }
    }

    pub fn paths_to(&self, end: NodeLabel) -> u64 {
        self.nodes.get(&end).unwrap().ways_to_get_here.unwrap()
    }

    pub fn paths_to_with_dac_and_fft(&self, end: NodeLabel) -> u64 {
        self.nodes.get(&end).unwrap().specific_knowledge[BOTH]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parsing_nodes() {
        let test_node = Node::new("aaa: bbb ccc ddd eee");
        assert_eq!(test_node.label, [b'a', b'a', b'a']);
        assert_eq!(test_node.children_labels[0], [b'b', b'b', b'b']);
        assert_eq!(test_node.children_labels[3], [b'e', b'e', b'e']);
    }
}
