pub const PROJECT_NAME: &str = "Soroban ZK Sentinel";

#[cfg(test)]
mod tests {
    use super::PROJECT_NAME;

    #[test]
    fn project_name_is_stable() {
        assert_eq!(PROJECT_NAME, "Soroban ZK Sentinel");
    }
}
