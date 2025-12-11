use nalgebra::{Vector3, vector};
use std::collections::VecDeque;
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

    pub fn learn_about_parents(&mut self, ways: u64) {
        add_to_option!(self.ways_to_get_here, ways);
    }

    pub fn learn_about_parents_specific_knowledge(
        &mut self,
        mut specific_knowledge: SpecificKnowledge,
    ) {
        // print_bytes!("=====================Child is learning: ", &self.label);
        // println!("Current knowledge");
        // dbg!(self.specific_knowledge);
        // println!("Incoming knowledge");
        // dbg!(specific_knowledge);

        if self.is_dac {
            specific_knowledge[BOTH] += specific_knowledge[FFT];
        } else if self.is_fft {
            specific_knowledge[BOTH] += specific_knowledge[DAC];
        }

        // if (specific_knowledge[BOTH] == 0)
        //     && (((self.specific_knowledge[FFT] != 0) && (specific_knowledge[DAC] != 0))
        //         || ((self.specific_knowledge[DAC] != 0) && (specific_knowledge[FFT] != 0)))
        // {
        //     dbg!(specific_knowledge[BOTH]);
        //     println!("MERGE HAS HAPPENED!!!");
        //     self.specific_knowledge[BOTH] += 1;
        // }

        self.specific_knowledge += specific_knowledge;
        // dbg!(self.specific_knowledge);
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
            println!("INSERTING");
            let mut dummy_node = Node::new("out: ");
            dummy_node.label = end;
            dummy_node
        });

        // Ensure every child knows their parents
        for (parent, children) in links {
            // print_bytes!("Parent: ", &parent);
            for child_label in children {
                // print_bytes!("Child: ", &child_label);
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
            dac_node.specific_knowledge[DAC] = 1;
            dac_node.is_dac = true;
        }

        if let Some(fft_node) = nodes.get_mut(b"fft") {
            fft_node.specific_knowledge[FFT] = 1;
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
        while let Some(curr_node_label) = self.exploration_queue.pop_front() {
            // println!("Queue contains: ");
            // for node_label in &self.exploration_queue {
            //     print_bytes!("   ", node_label);
            // }
            // print_bytes!("Exploring:", &curr_node_label);
            let curr_node = self.nodes.get(&curr_node_label).unwrap();

            // TODO: EXPENSIVE!!!! Fix later
            for child in &curr_node.children_labels {
                if !self.exploration_queue.contains(child) {
                    self.exploration_queue.push_back(*child);
                }
            }

            // This node knows how many ways you can get there. Move on
            if curr_node.is_explored() {
                continue;
            }

            let mut curr_node_can_be_explored = true;
            let mut combined_parent_possibilities = 0u64;
            let mut parent_specific_knowledge_vec: Vec<SpecificKnowledge> = vec![];

            for parent_node_label in &curr_node.parent_labels {
                let parent_node = self.nodes.get(parent_node_label).unwrap();
                // println!("Examining Parent");
                // dbg!(parent_node);
                if parent_node.is_not_explored() {
                    self.exploration_queue.push_front(*parent_node_label);
                    curr_node_can_be_explored = false;
                } else {
                    combined_parent_possibilities += parent_node.ways_to_get_here.unwrap();
                    parent_specific_knowledge_vec.push(parent_node.specific_knowledge);
                }
            }

            if curr_node_can_be_explored {
                let curr_node = self.nodes.get_mut(&curr_node_label).unwrap();
                curr_node.learn_about_parents(combined_parent_possibilities);
                for parent_specific_knowledge in parent_specific_knowledge_vec {
                    curr_node.learn_about_parents_specific_knowledge(parent_specific_knowledge);
                }
            }
        }
    }

    pub fn paths_to(&self, end: NodeLabel) -> u64 {
        // for node in &self.nodes {
        //     dbg!(bytes_to_str!(&node.1.label));
        //     dbg!(&node.1.ways_to_get_here);
        //     for child in &node.1.parent_labels {
        //         dbg!(bytes_to_str!(child));
        //     }
        // }
        self.nodes.get(&end).unwrap().ways_to_get_here.unwrap()
    }

    pub fn paths_to_with_dac_and_fft(&self, end: NodeLabel) -> u64 {
        // for node in &self.nodes {
        //     dbg!(bytes_to_str!(&node.1.label));
        //     dbg!(&node.1.ways_to_get_here);
        //     for child in &node.1.parent_labels {
        //         dbg!(bytes_to_str!(child));
        //     }
        // }
        dbg!(self.nodes.get(&end).unwrap());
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
