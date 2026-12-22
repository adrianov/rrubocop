mod avoid_setup_hook;
mod have_http_status;
mod http_status;
mod http_status_name_consistency;
mod inferred_spec_type;
mod minitest_assertions;
mod negation_be_valid;
mod travel_around;

use crate::cop::registry::CopRegistry;

pub fn register_all(registry: &mut CopRegistry) {
    crate::register_cops!(registry;
        avoid_setup_hook::AvoidSetupHook,
        have_http_status::HaveHttpStatus,
        http_status::HttpStatus,
        http_status_name_consistency::HttpStatusNameConsistency,
        inferred_spec_type::InferredSpecType,
        minitest_assertions::MinitestAssertions,
        negation_be_valid::NegationBeValid,
        travel_around::TravelAround,
    );
}
