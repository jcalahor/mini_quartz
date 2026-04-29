use crate::dag::{build_dag, build_reverse_dag, eval, propagate, topo_sort};
use crate::expr::Expr;
use std::collections::HashMap;
use std::collections::HashSet;

#[derive(Debug, Clone, Copy)]
pub struct Change {
    pub id: uuid::Uuid,
    pub key: &'static str,
    pub value: f32,
}

#[derive(Debug, Clone)]
pub struct RawChange {
    pub key: &'static str,
    pub value: f32,
}

pub struct Engine {
    values: HashMap<&'static str, f32>,
    formulas: HashMap<&'static str, Expr>,
    reverse: HashMap<&'static str, Vec<&'static str>>,
    topo: Vec<&'static str>,
    dirty: HashSet<&'static str>,
}

impl Engine {
    pub fn new(formulas: HashMap<&'static str, Expr>) -> Self {
        let dag = build_dag(&formulas);
        let reverse = build_reverse_dag(&dag.edges);
        let topo: Vec<&str> = topo_sort(&dag.edges);

        Self {
            values: HashMap::new(),
            formulas,
            reverse,
            topo,
            dirty: HashSet::new(),
        }
    }

    pub fn set(&mut self, key: &'static str, value: f32) -> Vec<RawChange> {
        let mut changes = vec![];

        // 1. check if value actually changed
        let changed = match self.values.get(key) {
            Some(&old) => (old - value).abs() > f32::EPSILON,
            None => true,
        };

        if !changed {
            return changes; // 🚀 skip everything
        }

        // 2. update value
        self.values.insert(key, value);
        changes.push(RawChange { key, value });

        // 3. mark downstream nodes dirty
        let affected = propagate(key, &self.reverse);
        for node in &affected {
            self.dirty.insert(*node);
        }

        let affected_set: HashSet<_> = affected.iter().copied().collect();

        // 4. recompute ONLY dirty nodes in topo order
        for node in &self.topo {
            if !affected_set.contains(node) {
                continue;
            }

            if !self.dirty.contains(node) {
                continue;
            }

            if let Some(expr) = self.formulas.get(node) {
                let new_val = eval(expr, &self.values);

                let old_val = self.values.get(node).copied().unwrap_or(0.0);

                // 5. only propagate further if value actually changed
                if (new_val - old_val).abs() > f32::EPSILON {
                    self.values.insert(*node, new_val);

                    changes.push(RawChange {
                        key: node,
                        value: new_val,
                    });

                    // mark its dependents dirty
                    if let Some(children) = self.reverse.get(node) {
                        for &child in children {
                            self.dirty.insert(child);
                        }
                    }
                }

                // 6. clean node
                self.dirty.remove(node);
            }
        }
        changes
    }

    pub fn get(&self, key: &str) -> f32 {
        *self.values.get(key).unwrap_or(&0.0)
    }
}
