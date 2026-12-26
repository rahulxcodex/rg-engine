//! Ranked nodes and source-accounted wallets. Each rank is a separate node.
use super::Id;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

pub type Build = BTreeSet<Id>;
#[derive(Clone, Debug)]
pub struct Node {
    pub wallet: Id,
    pub price: u32,
    pub requires: Build,
    pub excludes: Build,
    pub entitlement: Option<Id>,
    pub refundable: bool,
}
#[derive(Debug, PartialEq)]
pub enum Error {
    Unknown(Id),
    Cycle(Id),
    Missing(Id, Id),
    Conflict(Id, Id),
    Locked(Id),
    Funds(Id),
    Overflow(Id),
    InvalidPrice(Id),
}
pub struct Tree(BTreeMap<Id, Node>);
impl Tree {
    pub fn new(nodes: BTreeMap<Id, Node>) -> Result<Self, Error> {
        let mut done = Build::new();
        for (&id, n) in &nodes {
            if n.price == 0 {
                return Err(Error::InvalidPrice(id));
            }
            for &other in n.requires.union(&n.excludes) {
                if !nodes.contains_key(&other) {
                    return Err(Error::Unknown(other));
                }
            }
        }
        while done.len() < nodes.len() {
            let before = done.len();
            for (&id, n) in &nodes {
                if n.requires.is_subset(&done) {
                    done.insert(id);
                }
            }
            if before == done.len() {
                return Err(Error::Cycle(
                    *nodes.keys().find(|k| !done.contains(k)).unwrap(),
                ));
            }
        }
        for &id in nodes.keys() {
            let mut closure = Build::from([id]);
            loop {
                let count = closure.len();
                for k in closure.clone() {
                    closure.extend(&nodes[&k].requires)
                }
                if count == closure.len() {
                    break;
                }
            }
            for &k in &closure {
                if let Some(&other) = closure.intersection(&nodes[&k].excludes).next() {
                    return Err(Error::Conflict(k, other));
                }
            }
        }
        Ok(Self(nodes))
    }
    pub fn node(&self, id: Id) -> Option<&Node> {
        self.0.get(&id)
    }
}
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct Ledger {
    // Stable occurrence -> wallet credits. Refits never mutate this map.
    grants: BTreeMap<Id, (Id, u32)>,
    learned: Build,
}
impl Ledger {
    pub fn grant(&mut self, source: Id, wallet: Id, amount: u32) -> bool {
        if self.grants.contains_key(&source) {
            return false;
        }
        self.grants.insert(source, (wallet, amount));
        true
    }
    pub fn learned(&self) -> &Build {
        &self.learned
    }
    pub fn preview(
        &self,
        tree: &Tree,
        next: &Build,
        access: &Build,
    ) -> Result<BTreeMap<Id, u32>, Error> {
        let mut left = BTreeMap::<Id, u32>::new();
        for &(wallet, amount) in self.grants.values() {
            let value = left.entry(wallet).or_default();
            *value = value.checked_add(amount).ok_or(Error::Overflow(wallet))?;
        }
        for &id in self.learned.difference(next) {
            if !tree.node(id).ok_or(Error::Unknown(id))?.refundable {
                return Err(Error::Locked(id));
            }
        }
        for &id in next {
            let node = tree.node(id).ok_or(Error::Unknown(id))?;
            if node.entitlement.is_some_and(|key| !access.contains(&key)) {
                return Err(Error::Locked(id));
            }
            if let Some(&key) = node.requires.difference(next).next() {
                return Err(Error::Missing(id, key));
            }
            if let Some(&key) = node.excludes.intersection(next).next() {
                return Err(Error::Conflict(id, key));
            }
            let value = left.entry(node.wallet).or_default();
            *value = value
                .checked_sub(node.price)
                .ok_or(Error::Funds(node.wallet))?;
        }
        Ok(left)
    }
    pub fn refit(&mut self, tree: &Tree, next: Build, access: &Build) -> Result<(), Error> {
        self.preview(tree, &next, access)?;
        self.learned = next;
        Ok(())
    }
}
