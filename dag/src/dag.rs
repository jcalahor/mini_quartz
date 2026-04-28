use crate::expr::Expr;
use std::collections::{HashMap, HashSet, VecDeque};

pub fn collect(expr: &Expr, set: &mut HashSet<&'static str>) {
    match expr {
        Expr::Ref(name) => {
            set.insert(name);
        }

        Expr::Const(_) => {}

        Expr::Add(a, b) | Expr::Sub(a, b) | Expr::Mul(a, b) | Expr::Div(a, b) => {
            collect(a, set);
            collect(b, set);
        }
    }
}

pub struct Dag {
    pub edges: HashMap<&'static str, Vec<&'static str>>,
}

pub fn build_dag(formulas: &HashMap<&'static str, Expr>) -> Dag {
    let mut edges: HashMap<&'static str, Vec<&'static str>> = HashMap::new();

    for (target, expr) in formulas {
        let mut deps = std::collections::HashSet::new();
        collect(expr, &mut deps);

        edges.insert(*target, deps.into_iter().collect());
    }

    Dag { edges }
}

pub fn build_reverse_dag(
    edges: &HashMap<&'static str, Vec<&'static str>>,
) -> HashMap<&'static str, Vec<&'static str>> {
    let mut reverse: HashMap<&'static str, Vec<&'static str>> = HashMap::new();

    for (target, deps) in edges {
        for dep in deps {
            reverse.entry(*dep).or_default().push(*target);
        }
    }

    reverse
}

pub fn propagate(
    start: &'static str,
    reverse: &HashMap<&'static str, Vec<&'static str>>,
) -> Vec<&'static str> {
    let mut visited = HashSet::new();
    let mut queue = VecDeque::new();

    queue.push_back(start);

    let mut order = vec![];

    while let Some(node) = queue.pop_front() {
        if let Some(children) = reverse.get(node) {
            for &child in children {
                if visited.insert(child) {
                    order.push(child);
                    queue.push_back(child);
                }
            }
        }
    }

    order
}

pub fn topo_sort(edges: &HashMap<&'static str, Vec<&'static str>>) -> Vec<&'static str> {
    let mut visited = HashSet::new();
    let mut order = Vec::new();

    fn dfs(
        node: &'static str,
        edges: &HashMap<&'static str, Vec<&'static str>>,
        visited: &mut HashSet<&'static str>,
        order: &mut Vec<&'static str>,
    ) {
        if visited.contains(node) {
            return;
        }

        visited.insert(node);

        if let Some(deps) = edges.get(node) {
            for &dep in deps {
                dfs(dep, edges, visited, order);
            }
        }

        order.push(node);
    }

    for &node in edges.keys() {
        dfs(node, edges, &mut visited, &mut order);
    }

    order
}

pub fn eval(expr: &Expr, ctx: &HashMap<&str, f32>) -> f32 {
    match expr {
        Expr::Const(v) => *v,
        Expr::Ref(name) => *ctx.get(name).unwrap_or(&0.0),

        Expr::Add(a, b) => eval(a, ctx) + eval(b, ctx),
        Expr::Sub(a, b) => eval(a, ctx) - eval(b, ctx),
        Expr::Mul(a, b) => eval(a, ctx) * eval(b, ctx),
        Expr::Div(a, b) => eval(a, ctx) / eval(b, ctx),
    }
}
