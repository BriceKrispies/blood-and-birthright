//! The four full runs from brief section 9. They are declared here so the suite can list them, but none is
//! implemented. Each reports "not implemented" and never success.

use super::{Ctx, Outcome, Scenario};

pub struct Skeleton(pub &'static str);

impl Scenario for Skeleton {
    fn name(&self) -> &'static str {
        self.0
    }

    fn run(&self, ctx: &mut Ctx) -> Outcome {
        let _ = ctx.ev.event(
            "scenario",
            serde_json::json!({"name": self.0, "implemented": false}),
        );
        Outcome::not_implemented(format!(
            "the '{}' run is not implemented yet; this is a skeleton, not a pass",
            self.0
        ))
    }
}
