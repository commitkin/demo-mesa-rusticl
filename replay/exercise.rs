// Compiled alongside freshly generated bindings and Mesa's ResourceType implementation.
#[path = "rusticl_mesa_bindings.rs"]
mod bindings;
use bindings::*;

include!("resource_type.rs");

fn main() {
    let mut tmpl = pipe_resource::default();
    ResourceType::Staging.apply(&mut tmpl);
    assert_eq!(tmpl.usage(), pipe_resource_usage::PIPE_USAGE_STAGING);
    ResourceType::Immutable.apply(&mut tmpl);
    assert_eq!(tmpl.usage(), pipe_resource_usage::PIPE_USAGE_IMMUTABLE);
}

