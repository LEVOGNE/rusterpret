use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet, BinaryHeap, HashMap, VecDeque};

struct Graph {
    names: Vec<String>,
    index: HashMap<String, usize>,
    edges: Vec<Vec<(usize, u32)>>,
}
impl Graph {
    fn new() -> Graph {
        Graph { names: Vec::new(), index: HashMap::new(), edges: Vec::new() }
    }
    fn node(&mut self, name: &str) -> usize {
        if let Some(&id) = self.index.get(name) {
            return id;
        }
        self.names.push(name.to_string());
        self.edges.push(Vec::new());
        self.index.insert(name.to_string(), self.names.len() - 1);
        self.names.len() - 1
    }
    fn link(&mut self, a: &str, b: &str, cost: u32, both: bool) {
        let (a, b) = (self.node(a), self.node(b));
        self.edges[a].push((b, cost));
        if both {
            self.edges[b].push((a, cost));
        }
    }
    fn parse(text: &str) -> Graph {
        let mut graph = Graph::new();
        for line in text.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#')) {
            let (pair, cost) = line.split_once(':').map_or((line, 1), |(p, c)| (p, c.trim().parse().unwrap_or(1)));
            if let Some((a, b)) = pair.split_once("<->") {
                graph.link(a.trim(), b.trim(), cost, true);
            } else if let Some((a, b)) = pair.split_once("->") {
                graph.link(a.trim(), b.trim(), cost, false);
            } else {
                graph.node(pair.trim());
            }
        }
        graph
    }
    fn shortest(&self, from: usize) -> (Vec<Option<u32>>, Vec<Option<usize>>) {
        let mut distance = vec![None; self.names.len()];
        let mut previous = vec![None; self.names.len()];
        let mut heap = BinaryHeap::from([Reverse((0u32, from))]);
        distance[from] = Some(0);
        while let Some(Reverse((cost, node))) = heap.pop() {
            if distance[node].is_some_and(|best| cost > best) {
                continue;
            }
            for &(next, step) in &self.edges[node] {
                let candidate = cost + step;
                if distance[next].is_none_or(|best| candidate < best) {
                    distance[next] = Some(candidate);
                    previous[next] = Some(node);
                    heap.push(Reverse((candidate, next)));
                }
            }
        }
        (distance, previous)
    }
    fn path(&self, previous: &[Option<usize>], to: usize) -> Vec<&str> {
        let mut path: Vec<&str> = std::iter::successors(Some(to), |n| previous[*n]).map(|n| self.names[n].as_str()).collect();
        path.reverse();
        path
    }
    fn breadth_first(&self, from: usize) -> Vec<Vec<&str>> {
        let mut levels: Vec<Vec<&str>> = Vec::new();
        let mut seen = vec![false; self.names.len()];
        let mut queue = VecDeque::from([(from, 0usize)]);
        seen[from] = true;
        while let Some((node, level)) = queue.pop_front() {
            if levels.len() <= level {
                levels.push(Vec::new());
            }
            levels[level].push(&self.names[node]);
            for &(next, _) in &self.edges[node] {
                if !std::mem::replace(&mut seen[next], true) {
                    queue.push_back((next, level + 1));
                }
            }
        }
        levels
    }
    fn topological(&self) -> Result<Vec<&str>, Vec<&str>> {
        let mut incoming = vec![0usize; self.names.len()];
        for targets in &self.edges {
            for &(to, _) in targets {
                incoming[to] += 1;
            }
        }
        let mut ready: BTreeSet<(&str, usize)> = incoming.iter().enumerate().filter(|(_, n)| **n == 0).map(|(i, _)| (self.names[i].as_str(), i)).collect();
        let mut order = Vec::new();
        while let Some((name, node)) = ready.pop_first() {
            order.push(name);
            for &(next, _) in &self.edges[node] {
                incoming[next] -= 1;
                if incoming[next] == 0 {
                    ready.insert((&self.names[next], next));
                }
            }
        }
        if order.len() == self.names.len() { Ok(order) } else { Err(incoming.iter().enumerate().filter(|(_, n)| **n > 0).map(|(i, _)| self.names[i].as_str()).collect()) }
    }
    fn components(&self) -> Vec<Vec<&str>> {
        let mut parent: Vec<usize> = (0..self.names.len()).collect();
        fn find(parent: &mut Vec<usize>, node: usize) -> usize {
            if parent[node] != node {
                let root = find(parent, parent[node]);
                parent[node] = root;
            }
            parent[node]
        }
        for (from, targets) in self.edges.iter().enumerate() {
            for &(to, _) in targets {
                let (a, b) = (find(&mut parent, from), find(&mut parent, to));
                parent[a.max(b)] = a.min(b);
            }
        }
        let mut groups: BTreeMap<usize, Vec<&str>> = BTreeMap::new();
        for node in 0..self.names.len() {
            let root = find(&mut parent, node);
            groups.entry(root).or_default().push(&self.names[node]);
        }
        let mut groups: Vec<Vec<&str>> = groups.into_values().map(|mut g| { g.sort_unstable(); g }).collect();
        groups.sort_by_key(|g| (Reverse(g.len()), g[0]));
        groups
    }
    fn depth_first(&self, node: usize, seen: &mut Vec<bool>, depth: usize, out: &mut String) {
        seen[node] = true;
        out.push_str(&format!("{}{}\n", "  ".repeat(depth), self.names[node]));
        let mut targets: Vec<usize> = self.edges[node].iter().map(|(to, _)| *to).collect();
        targets.sort_by_key(|to| &self.names[*to]);
        for next in targets {
            if !seen[next] {
                self.depth_first(next, seen, depth + 1, out);
            }
        }
    }
    fn spanning_tree(&self) -> (u32, Vec<(String, String, u32)>) {
        let mut in_tree = vec![false; self.names.len()];
        let mut heap = BinaryHeap::from([Reverse((0u32, 0usize, 0usize))]);
        let (mut total, mut chosen) = (0, Vec::new());
        while let Some(Reverse((cost, node, from))) = heap.pop() {
            if std::mem::replace(&mut in_tree[node], true) {
                continue;
            }
            if node != from {
                total += cost;
                chosen.push((self.names[from].clone(), self.names[node].clone(), cost));
            }
            heap.extend(self.edges[node].iter().filter(|(to, _)| !in_tree[*to]).map(|(to, step)| Reverse((*step, *to, node))));
        }
        (total, chosen)
    }
}

const ROADS: &str = "Berlin <-> Hamburg: 289\nBerlin <-> Leipzig: 190\nLeipzig <-> Nürnberg: 280\nNürnberg <-> München: 170\nHamburg <-> Bremen: 126\nBremen <-> Köln: 320\nKöln <-> Frankfurt: 190\nFrankfurt <-> Nürnberg: 225\nFrankfurt <-> Stuttgart: 205\nStuttgart <-> München: 232\nHamburg <-> Hannover: 151\nHannover <-> Frankfurt: 350\nHannover <-> Berlin: 286\n# islands\nSylt\nRügen <-> Usedom: 110\n";
const TASKS: &str = "design -> build\nbuild -> test\ndesign -> docs\ntest -> release\ndocs -> release\nplan -> design\nrelease -> announce\nbudget -> plan\nbudget -> hire\nhire -> build\n";

pub fn run(x: i32) -> String {
    let roads = Graph::parse(ROADS);
    let start = x.rem_euclid(roads.names.len() as i32) as usize;
    match x.rem_euclid(6) {
        0 => {
            let (distance, previous) = roads.shortest(start);
            let mut lines: Vec<String> = distance.iter().enumerate().map(|(node, d)| match d {
                Some(d) => format!("{:<12}{d:>5} km via {}", roads.names[node], roads.path(&previous, node).join(" → ")),
                None => format!("{:<12}  unreachable", roads.names[node]),
            }).collect();
            lines.sort_by_key(|l| l.chars().skip(12).collect::<String>().trim().split(' ').next().and_then(|d| d.parse::<u32>().ok()).unwrap_or(u32::MAX));
            format!("from {}\n{}", roads.names[start], lines.join("\n"))
        }
        1 => roads.breadth_first(start).iter().enumerate().map(|(level, names)| format!("{level}: {}", names.join(", "))).collect::<Vec<_>>().join("\n"),
        2 => {
            let tasks = Graph::parse(TASKS);
            let cyclic = Graph::parse(&format!("{TASKS}announce -> plan\nextra -> extra2\n"));
            format!("{:?}\n{:?}", tasks.topological(), cyclic.topological())
        }
        3 => format!("{:?}", roads.components()),
        4 => {
            let mut out = String::new();
            roads.depth_first(start, &mut vec![false; roads.names.len()], 0, &mut out);
            out
        }
        _ => {
            let (total, chosen) = roads.spanning_tree();
            let mut grid = Graph::new();
            for i in 0..60u32 {
                grid.link(&format!("n{}", i), &format!("n{}", (i * 7 + 1) % 60), i % 13 + 1, true);
                grid.link(&format!("n{}", i), &format!("n{}", (i + 1) % 60), (i * x.unsigned_abs()) % 17 + 1, i % 3 != 0);
            }
            let (distance, _) = grid.shortest(0);
            format!("{total} km: {chosen:?}\n{:?}\n{:?}", distance.iter().map(|d| d.unwrap_or(0)).collect::<Vec<_>>(), grid.spanning_tree().0)
        }
    }
}
