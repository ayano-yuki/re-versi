use std::collections::HashMap;

pub(super) const TRUE: i32 = 1;
pub(super) const FALSE: i32 = -1;

/// Shared Tseitin gates, constant folding, and linear at-most-one constraints.
pub(super) struct Cnf {
    pub variables: i32,
    pub clauses: Vec<Vec<i32>>,
    gates: HashMap<(i32, i32), i32>,
}

impl Cnf {
    pub fn new() -> Self {
        Self {
            variables: 1,
            clauses: vec![vec![TRUE]],
            gates: HashMap::new(),
        }
    }

    pub fn variable(&mut self) -> i32 {
        self.variables += 1;
        self.variables
    }

    pub fn clause(&mut self, literals: &[i32]) {
        if literals.contains(&TRUE) {
            return;
        }
        let mut clause: Vec<_> = literals.iter().copied().filter(|&v| v != FALSE).collect();
        clause.sort_unstable();
        clause.dedup();
        if !clause.iter().any(|v| clause.contains(&-v)) {
            self.clauses.push(clause);
        }
    }

    pub fn and(&mut self, a: i32, b: i32) -> i32 {
        if a == FALSE || b == FALSE || a == -b {
            return FALSE;
        }
        if a == TRUE || a == b {
            return b;
        }
        if b == TRUE {
            return a;
        }
        let key = if a < b { (a, b) } else { (b, a) };
        if let Some(&v) = self.gates.get(&key) {
            return v;
        }
        let v = self.variable();
        self.clause(&[-v, a]);
        self.clause(&[-v, b]);
        self.clause(&[v, -a, -b]);
        self.gates.insert(key, v);
        v
    }

    pub fn or(&mut self, a: i32, b: i32) -> i32 {
        -self.and(-a, -b)
    }

    pub fn any(&mut self, literals: &[i32]) -> i32 {
        literals.iter().fold(FALSE, |v, &lit| self.or(v, lit))
    }

    pub fn equal(&mut self, a: i32, b: i32) {
        self.clause(&[-a, b]);
        self.clause(&[a, -b]);
    }

    pub fn exactly_one(&mut self, literals: &[i32]) {
        self.clause(literals);
        let mut prior = FALSE;
        for &lit in literals {
            self.clause(&[-prior, -lit]);
            prior = self.or(prior, lit);
        }
    }

    /// Redundant known pass count avoids rediscovering a global pigeonhole argument.
    pub fn exactly(&mut self, literals: &[i32], count: usize) {
        if count == 1 {
            self.exactly_one(literals);
            return;
        }
        let mut atleast = vec![FALSE; count + 2];
        atleast[0] = TRUE;
        for &lit in literals {
            for j in (1..atleast.len()).rev() {
                let increase = self.and(atleast[j - 1], lit);
                atleast[j] = self.or(atleast[j], increase);
            }
        }
        self.clause(&[atleast[count]]);
        self.clause(&[-atleast[count + 1]]);
    }
}
