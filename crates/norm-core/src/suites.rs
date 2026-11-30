//! Contract suites the compiled product can verify and execute.

use crate::{
    A1_CLI_CASE_COUNT, A1_CLI_CONTRACT_DIGEST, A1_CLI_SUITE_ID, COLLECT_API_VERSION,
    COLLECT_V2_API_VERSION, COLLECT_V2_CLI_CASE_COUNT, COLLECT_V2_CLI_SUITE_ID,
    COLLECT_V2_CONTRACT_DIGEST, ERROR_API_VERSION, INIT_API_VERSION, PARSE_API_VERSION,
    SCAN_API_VERSION, VALIDATE_API_VERSION,
};

/// One frozen CLI contract suite shipped by this product.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ContractSuite {
    /// Frozen suite identifier.
    pub id: &'static str,
    /// Executable cases in the suite.
    pub case_count: usize,
    /// SHA-256 identity of the exact locked bundle.
    pub contract_digest: &'static str,
    /// Machine API identifiers a compatible candidate must list.
    pub required_machine_apis: &'static [&'static str],
}

/// The frozen initial A1 CLI suite.
pub const A1_CLI_SUITE: ContractSuite = ContractSuite {
    id: A1_CLI_SUITE_ID,
    case_count: A1_CLI_CASE_COUNT,
    contract_digest: A1_CLI_CONTRACT_DIGEST,
    required_machine_apis: &[
        PARSE_API_VERSION,
        COLLECT_API_VERSION,
        VALIDATE_API_VERSION,
        INIT_API_VERSION,
        SCAN_API_VERSION,
        ERROR_API_VERSION,
    ],
};

/// The batch (multi-target) collect suite.
pub const COLLECT_V2_CLI_SUITE: ContractSuite = ContractSuite {
    id: COLLECT_V2_CLI_SUITE_ID,
    case_count: COLLECT_V2_CLI_CASE_COUNT,
    contract_digest: COLLECT_V2_CONTRACT_DIGEST,
    required_machine_apis: &[COLLECT_V2_API_VERSION],
};

/// Every suite shipped by this product, primary suite first.
pub const CONTRACT_SUITES: [ContractSuite; 2] = [A1_CLI_SUITE, COLLECT_V2_CLI_SUITE];

/// Return the suite with the exact identifier, if this product ships it.
#[must_use]
pub fn contract_suite(id: &str) -> Option<&'static ContractSuite> {
    CONTRACT_SUITES.iter().find(|suite| suite.id == id)
}
