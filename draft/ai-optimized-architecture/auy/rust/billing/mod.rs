pub(crate) mod adapters;
pub(crate) mod api;
pub(crate) mod composition;
#[path = "use-cases/mod.rs"]
pub(crate) mod use_cases;

#[cfg(test)]
#[path = "tests/billing_test.rs"]
mod tests;
