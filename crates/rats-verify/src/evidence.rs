//! Evidence-role registration and fail-closed grade admission.
//!
//! A receipt's role states what kind of evidence it is. This module keeps the
//! registered roles and the grades each role may satisfy. The deterministic
//! simulation role is deliberately narrow: a simulated trace is replay
//! evidence and never native, device, visual, browser, or host-portability
//! evidence.

use crate::host_portability::HostEvidenceGrade;

/// Stable role identity for deterministic simulation evidence.
pub const EVIDENCE_ROLE_DETERMINISTIC_SIMULATION: &str = "deterministic-simulation";

/// Stable grade identity for deterministic simulation evidence.
pub const EVIDENCE_GRADE_DETERMINISTIC_SIMULATION: &str = "deterministic-simulation";

/// Grade a receipt claims, across the repository's evidence families.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum EvidenceGrade {
    /// Exact-target compilation.
    Compile,
    /// Replay of a pure model under a deterministic scheduler.
    DeterministicSimulation,
    /// Tests executed on a named native host.
    NativeHostTest,
    /// Runtime smoke executed on a named native host.
    NativeRuntimeSmoke,
    /// Runtime evidence from an Android device or emulator.
    DeviceRuntime,
    /// Renderer screenshot or visual artifact.
    VisualSnapshot,
    /// Runtime evidence in a browser.
    BrowserRuntime,
}

impl EvidenceGrade {
    /// Returns the stable receipt spelling.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Compile => "compile",
            Self::DeterministicSimulation => EVIDENCE_GRADE_DETERMINISTIC_SIMULATION,
            Self::NativeHostTest => "native-host-test",
            Self::NativeRuntimeSmoke => "native-runtime-smoke",
            Self::DeviceRuntime => "device-runtime",
            Self::VisualSnapshot => "visual-snapshot",
            Self::BrowserRuntime => "browser-runtime",
        }
    }

    /// Parses a stable receipt spelling.
    #[must_use]
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "compile" => Some(Self::Compile),
            EVIDENCE_GRADE_DETERMINISTIC_SIMULATION => Some(Self::DeterministicSimulation),
            "native-host-test" => Some(Self::NativeHostTest),
            "native-runtime-smoke" => Some(Self::NativeRuntimeSmoke),
            "device-runtime" => Some(Self::DeviceRuntime),
            "visual-snapshot" => Some(Self::VisualSnapshot),
            "browser-runtime" => Some(Self::BrowserRuntime),
            _ => None,
        }
    }
}

impl From<HostEvidenceGrade> for EvidenceGrade {
    fn from(grade: HostEvidenceGrade) -> Self {
        match grade {
            HostEvidenceGrade::Compile => Self::Compile,
            HostEvidenceGrade::NativeHostTest => Self::NativeHostTest,
            HostEvidenceGrade::NativeRuntimeSmoke => Self::NativeRuntimeSmoke,
            HostEvidenceGrade::BrowserRuntime => Self::BrowserRuntime,
        }
    }
}

/// Registered evidence-role policy.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EvidenceRoleDescriptor {
    /// Stable role identity.
    pub id: &'static str,
    /// Grades this role is allowed to satisfy.
    pub accepted_grades: &'static [EvidenceGrade],
    /// Explicit boundary this role never crosses.
    pub non_claims: &'static str,
}

const DETERMINISTIC_SIMULATION_ACCEPTED: &[EvidenceGrade] =
    &[EvidenceGrade::DeterministicSimulation];

/// All registered evidence roles.
pub const EVIDENCE_ROLES: &[EvidenceRoleDescriptor] = &[EvidenceRoleDescriptor {
    id: EVIDENCE_ROLE_DETERMINISTIC_SIMULATION,
    accepted_grades: DETERMINISTIC_SIMULATION_ACCEPTED,
    non_claims: "simulation and replay evidence never satisfy native, device, visual, browser, or host-portability grades",
}];

/// Returns the registered descriptor for a role identity.
#[must_use]
pub fn evidence_role(id: &str) -> Option<&'static EvidenceRoleDescriptor> {
    EVIDENCE_ROLES.iter().find(|role| role.id == id)
}

/// One offered evidence claim.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EvidenceClaim {
    /// Registered role identity.
    pub role: &'static str,
    /// Grade the receipt claims.
    pub grade: EvidenceGrade,
}

impl EvidenceClaim {
    /// Offers deterministic simulation evidence at a claimed grade.
    #[must_use]
    pub const fn simulation(grade: EvidenceGrade) -> Self {
        Self {
            role: EVIDENCE_ROLE_DETERMINISTIC_SIMULATION,
            grade,
        }
    }

    /// Offers a simulation receipt using a stable grade spelling.
    ///
    /// # Errors
    ///
    /// Returns a rejection for an unregistered grade spelling.
    pub fn simulation_from_spelling(grade: &str) -> Result<Self, EvidenceRoleRejection> {
        let Some(grade) = EvidenceGrade::parse(grade) else {
            return Err(EvidenceRoleRejection {
                role: EVIDENCE_ROLE_DETERMINISTIC_SIMULATION.to_string(),
                grade: grade.to_string(),
                message: format!("evidence grade '{grade}' is not registered"),
            });
        };
        Ok(Self::simulation(grade))
    }

    /// Validates the claim against its registered role.
    ///
    /// # Errors
    ///
    /// Returns a rejection for an unknown role or a grade the role may not
    /// satisfy.
    pub fn validate(&self) -> Result<(), EvidenceRoleRejection> {
        let Some(descriptor) = evidence_role(self.role) else {
            return Err(EvidenceRoleRejection {
                role: self.role.to_string(),
                grade: self.grade.as_str().to_string(),
                message: format!("evidence role '{}' is not registered", self.role),
            });
        };
        if descriptor.accepted_grades.contains(&self.grade) {
            return Ok(());
        }
        Err(EvidenceRoleRejection {
            role: self.role.to_string(),
            grade: self.grade.as_str().to_string(),
            message: format!(
                "evidence role '{}' cannot satisfy grade '{}': {}",
                self.role,
                self.grade.as_str(),
                descriptor.non_claims
            ),
        })
    }
}

/// One rejected evidence claim.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EvidenceRoleRejection {
    /// Role that made the claim.
    pub role: String,
    /// Claimed grade spelling.
    pub grade: String,
    /// Stable diagnostic naming role, grade, and boundary.
    pub message: String,
}

impl std::fmt::Display for EvidenceRoleRejection {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.message)
    }
}

impl std::error::Error for EvidenceRoleRejection {}

#[cfg(test)]
mod tests {
    use super::{
        EVIDENCE_GRADE_DETERMINISTIC_SIMULATION, EVIDENCE_ROLE_DETERMINISTIC_SIMULATION,
        EVIDENCE_ROLES, EvidenceClaim, EvidenceGrade, evidence_role,
    };
    use crate::host_portability::HostEvidenceGrade;

    #[test]
    fn deterministic_simulation_role_is_registered() {
        let descriptor = evidence_role(EVIDENCE_ROLE_DETERMINISTIC_SIMULATION)
            .expect("deterministic simulation role is registered");
        assert_eq!(
            descriptor.accepted_grades,
            [EvidenceGrade::DeterministicSimulation]
        );
        assert!(descriptor.non_claims.contains("host-portability"));
        assert!(EVIDENCE_ROLES.iter().any(|role| {
            role.id == EVIDENCE_ROLE_DETERMINISTIC_SIMULATION
                && role
                    .accepted_grades
                    .contains(&EvidenceGrade::DeterministicSimulation)
        }));
    }

    #[test]
    fn simulation_grade_spelling_is_stable() {
        assert_eq!(
            EvidenceGrade::DeterministicSimulation.as_str(),
            EVIDENCE_GRADE_DETERMINISTIC_SIMULATION
        );
        assert_eq!(
            EvidenceGrade::parse(EVIDENCE_GRADE_DETERMINISTIC_SIMULATION),
            Some(EvidenceGrade::DeterministicSimulation)
        );
    }

    #[test]
    fn simulation_receipt_as_native_runtime_smoke_is_rejected() {
        let receipt = EvidenceClaim::simulation_from_spelling("native-runtime-smoke")
            .expect("grade spelling is registered");
        let rejection = receipt.validate().expect_err("grade must be rejected");
        assert_eq!(rejection.role, EVIDENCE_ROLE_DETERMINISTIC_SIMULATION);
        assert_eq!(rejection.grade, "native-runtime-smoke");
        assert!(rejection.message.contains("native-runtime-smoke"));
        assert!(rejection.message.contains("host-portability"));
    }

    #[test]
    fn simulation_receipt_is_rejected_for_every_non_simulation_grade() {
        for grade in [
            EvidenceGrade::Compile,
            EvidenceGrade::NativeHostTest,
            EvidenceGrade::NativeRuntimeSmoke,
            EvidenceGrade::DeviceRuntime,
            EvidenceGrade::VisualSnapshot,
            EvidenceGrade::BrowserRuntime,
        ] {
            let rejection = EvidenceClaim::simulation(grade)
                .validate()
                .expect_err("non-simulation grade must be rejected");
            assert_eq!(rejection.grade, grade.as_str());
            assert!(rejection.message.contains(grade.as_str()));
        }
    }

    #[test]
    fn every_host_portability_grade_is_rejected_for_simulation() {
        for grade in [
            HostEvidenceGrade::Compile,
            HostEvidenceGrade::NativeHostTest,
            HostEvidenceGrade::NativeRuntimeSmoke,
            HostEvidenceGrade::BrowserRuntime,
        ] {
            let rejection = EvidenceClaim::simulation(EvidenceGrade::from(grade))
                .validate()
                .expect_err("host-portability grade must be rejected");
            assert_eq!(rejection.grade, grade.as_str());
        }
    }

    #[test]
    fn simulation_receipt_as_simulation_is_accepted() {
        let receipt = EvidenceClaim::simulation(EvidenceGrade::DeterministicSimulation);
        assert!(receipt.validate().is_ok());
    }

    #[test]
    fn unknown_role_or_grade_is_rejected() {
        let unregistered_grade =
            EvidenceClaim::simulation_from_spelling("made-up").expect_err("unknown grade");
        assert!(unregistered_grade.message.contains("not registered"));
        let unregistered_role = EvidenceClaim {
            role: "not-a-role",
            grade: EvidenceGrade::DeterministicSimulation,
        };
        let rejection = unregistered_role
            .validate()
            .expect_err("unknown role must be rejected");
        assert!(rejection.message.contains("not-a-role"));
    }
}
