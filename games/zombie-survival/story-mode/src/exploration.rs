//! Address-based walking, persistent kitchen stock and the local shard recess.
use super::*;
use valley::{AnchorId, DistrictId, atlas::landmark, homes::HOMES, routes};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Exploration {
    pub at: AnchorId,
    pub daylight_seconds: u64,
    pub searched: std::collections::BTreeSet<String>,
    pub arrived: Tick,
}

impl Default for Exploration {
    fn default() -> Self {
        Self {
            at: AnchorId::new(DistrictId::I, 1),
            daylight_seconds: 0,
            searched: Default::default(),
            arrived: 0,
        }
    }
}

impl Room {
    pub fn routes(&self) -> Vec<AnchorId> {
        let here = self.valley.walk.at;
        let ring = valley::atlas::district(here.district).walking_loop;
        let mut exits = vec![];
        for (a, b) in ring.iter().zip(ring.iter().cycle().skip(1)) {
            if a == &here {
                exits.push(*b);
            }
            if b == &here {
                exits.push(*a);
            }
        }
        for edge in routes::all_cross_district_edges() {
            if !routes::is_edge_unlocked(edge, |m| self.progress.missions_contains(m.into())) {
                continue;
            }
            if edge.from == here {
                exits.push(edge.to);
            }
            if edge.to == here && edge.bidirectional {
                exits.push(edge.from);
            }
        }
        exits.sort();
        exits.dedup();
        exits.retain(|a| *a != here);
        exits
    }

    pub fn walk_to(&mut self, destination: AnchorId) -> Result<(), Failure> {
        if !self.routes().contains(&destination) {
            return Err(Failure::Invalid);
        }
        if self.world.hp == 0
            || (self.world.defense.started && !self.world.walkers.is_empty())
            || self.world.defense.treatment.is_some()
            || self.actor.winding().is_some()
            || self.actor.recovery() > 0
        {
            return Err(Failure::Unsafe);
        }
        let here = landmark(self.valley.walk.at).ok_or(Failure::Invalid)?.coord;
        let there = landmark(destination).ok_or(Failure::Invalid)?.coord;
        let elapsed = (here.distance_m(there) / routes::FOOT_SPEED_PRACTICAL_MPS).ceil() as u64;
        self.valley.walk.daylight_seconds =
            self.valley.walk.daylight_seconds.saturating_add(elapsed);
        self.valley.walk.at = destination;
        self.valley.walk.arrived = self.actor.now();
        self.valley.streaming.update(there, (0., 0.));
        Ok(())
    }

    pub fn search_home(&mut self, address: &str) -> Result<atlas::LootDrop, Failure> {
        let (index, home) = HOMES
            .iter()
            .enumerate()
            .find(|(_, h)| h.id == address && h.near == self.valley.walk.at)
            .ok_or(Failure::Invalid)?;
        if self.valley.walk.searched.contains(address) {
            return Err(Failure::Invalid);
        }
        let supply = atlas::roll_container(index as u64 + 1, atlas::ContainerFamily::Kitchen);
        self.update_loadout(|inv, care| inv.pickup(supply.ic_id, supply.qty, care))?;
        self.valley.walk.searched.insert(home.id.into());
        Ok(supply)
    }
}
