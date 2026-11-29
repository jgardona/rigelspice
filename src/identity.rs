//! What identifies the application: where its manual is (feature 006).

/// The address of the online user manual: the one of the main branch of the repository.
pub fn manual_url() -> String {
    concat!(
        env!("CARGO_PKG_REPOSITORY"),
        "/blob/master/docs/manual/README.md"
    )
    .to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_manual_is_on_the_main_branch_of_the_repository() {
        assert_eq!(
            manual_url(),
            "https://github.com/jgardona/rigelspice/blob/master/docs/manual/README.md"
        );
    }
}
