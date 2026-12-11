pub mod adapter;
pub mod commit;
pub mod composition;
pub mod contract;
pub mod hydrate;
pub mod json;

#[cfg(test)]
mod commit_test {
    include!("commit.test.rs");
}
