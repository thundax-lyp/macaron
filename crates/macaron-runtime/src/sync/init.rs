//! Establish project relationships without publishing, importing or writing baselines.
use super::{
    relationship::{digest, inspect, Choices, Pending, Problem},
    sources::{branch, live, own, Branches},
};
use crate::provider::Native;
use serde_json::Value;

#[derive(Clone, Copy)]
pub enum Mode<'a> {
    Automatic,
    Manual(&'a [(&'a str, &'a str)]),
    Preview,
}
pub enum Outcome {
    Ready(bool),
    Review {
        token: String,
        reviews: Vec<Value>,
        choices: Choices,
    },
    Failed(Problem),
}

pub fn prepare<T: Native>(
    Pending { locked, items }: Pending<'_>,
    mode: Mode<'_>,
    mut connect: impl FnMut() -> Option<T>,
) -> Option<Outcome> {
    let request = locked.request;
    let dir = request.home.join(".macaron");
    let platform = locked.platform;
    let mut branches = Branches::new();
    let policy = &locked.policy;
    let store = &locked.store;
    if items.iter().any(|(_, r)| r.version().is_none()) {
        if let Some(d) = own(platform, store, policy, &dir, request.source)? {
            branches.insert(policy.device(), d);
        }
    }
    for id in items.iter().flat_map(|(_, r)| r.missing()) {
        if let std::collections::btree_map::Entry::Vacant(e) = branches.entry(*id) {
            e.insert(branch(store, policy, *id)?);
        }
    }
    let mut reviews = vec![];
    let mut options = Choices::default();
    for (b, relation) in &items {
        let client = connect()?;
        let current = live(platform, &client, &dir, request.source, &locked.policy, b)?;
        let plan = inspect(
            relation,
            store,
            policy,
            &branches,
            (b, &current),
            &client,
            &mut options,
        )?;
        if let Some(plan) = plan {
            reviews.push(plan);
        }
    }
    if !reviews.is_empty() {
        let token = digest(&(
            "init-v1",
            request.channel,
            &locked.selected,
            locked.policy.version,
            &reviews,
        ))?;
        for review in &mut reviews {
            review.as_object_mut()?.remove("stamp");
        }

        let answers = match mode {
            Mode::Manual(a) if !a.is_empty() && !options.requires_separate_init() => a,
            _ => {
                return Some(Outcome::Review {
                    token,
                    reviews,
                    choices: options,
                })
            }
        };
        let [(id, answer)] = answers else {
            return Some(Outcome::Failed(Problem::Stale));
        };
        if *id != token {
            return Some(Outcome::Failed(Problem::Stale));
        }
        if *answer == "cancel" {
            return Some(Outcome::Failed(Problem::Cancelled));
        }
        if let Some((&device, _)) = options.question() {
            if answer
                .strip_prefix("initialize:")
                .and_then(|p| options.choose(device, p))
                .is_none()
            {
                return Some(Outcome::Failed(Problem::InvalidChoice));
            }
        } else if *answer != "initialize" {
            return Some(Outcome::Failed(Problem::Stale));
        }
    } else if matches!(mode,Mode::Manual(a) if !a.is_empty()) {
        return Some(Outcome::Failed(Problem::Stale));
    }
    if matches!(mode, Mode::Preview) {
        return Some(Outcome::Ready(items.is_empty()));
    }
    if !items.is_empty() {
        policy.check_projects(platform, &dir, &locked.scopes.projects)?;
    }
    for (_, relation) in items {
        let relation = relation.bind(&options)?;
        super::sources::write_state(
            platform,
            &dir,
            relation.name(),
            relation.version(),
            &relation,
        )?;
    }
    Some(Outcome::Ready(true))
}
