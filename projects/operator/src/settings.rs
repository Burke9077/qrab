//! The operator's settings, read once from its environment by `main`.
#[cfg(feature = "node-agent")]
use crate::address::Addressing;

#[derive(Clone)]
pub struct Settings {
    pub namespace: String,
    pub vm_image: String,
    /// `QRAB_VM_IMAGE_PULL_POLICY`: the pull policy of the Pods that run the
    /// manager image, VM Pods and NIC anchors.
    pub vm_image_pull_policy: PullPolicy,
    #[cfg(feature = "node-agent")]
    /// Stable per-NIC addresses. Guest NICs need them: each NIC's anchor
    /// Pod takes its address from its one-address pool on any node.
    pub nic_addresses: Option<Addressing>,
}

/// The variable that sets [`Settings::vm_image_pull_policy`].
pub const PULL_POLICY_ENV: &str = "QRAB_VM_IMAGE_PULL_POLICY";

/// The `imagePullPolicy` of VM Pods and NIC anchors. Their images are pinned
/// by digest, so neither value changes which image runs; `Always` makes the
/// registry authorize every container start.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PullPolicy {
    /// Pull only a missing image, so a node that holds it starts the Pod
    /// while the registry is unreachable.
    #[default]
    IfNotPresent,
    /// Ask the registry at every container start.
    Always,
}

impl PullPolicy {
    /// The value as Kubernetes spells it.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::IfNotPresent => "IfNotPresent",
            Self::Always => "Always",
        }
    }

    /// Parse [`PULL_POLICY_ENV`]: unset or empty is `IfNotPresent`. `Never`
    /// is refused: a node without the image could not start the VM.
    ///
    /// ```
    /// use qrab_operator::settings::PullPolicy;
    /// assert_eq!(PullPolicy::from_env(None), Ok(PullPolicy::IfNotPresent));
    /// assert_eq!(PullPolicy::from_env(Some("Always")), Ok(PullPolicy::Always));
    /// assert!(PullPolicy::from_env(Some("Never")).is_err());
    /// ```
    pub fn from_env(value: Option<&str>) -> Result<Self, String> {
        match value {
            None | Some("") | Some("IfNotPresent") => Ok(Self::IfNotPresent),
            Some("Always") => Ok(Self::Always),
            Some(_) => Err(format!("{PULL_POLICY_ENV} must be IfNotPresent or Always")),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_pull_policy_defaults_to_if_not_present_and_refuses_other_values() {
        for unset in [None, Some("")] {
            assert_eq!(PullPolicy::from_env(unset), Ok(PullPolicy::IfNotPresent));
        }
        assert_eq!(
            PullPolicy::from_env(Some("IfNotPresent")),
            Ok(PullPolicy::IfNotPresent)
        );
        assert_eq!(PullPolicy::from_env(Some("Always")), Ok(PullPolicy::Always));
        for refused in [
            "Never",
            "always",
            "ifnotpresent",
            " Always",
            "Always ",
            "junk",
        ] {
            assert_eq!(
                PullPolicy::from_env(Some(refused)),
                Err("QRAB_VM_IMAGE_PULL_POLICY must be IfNotPresent or Always".into()),
                "{refused:?}"
            );
        }
        for policy in [PullPolicy::IfNotPresent, PullPolicy::Always] {
            assert_eq!(PullPolicy::from_env(Some(policy.as_str())), Ok(policy));
        }
    }
}
