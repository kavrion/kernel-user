//! PID 1 plan and entry skeleton.
//!
//! `init_main` is the function the kernel will call in the first user process.
//! This skeleton validates an [`InitPlan`] and reports failures; the
//! privileged steps (mount, sethostname, spawn shell) are intentionally left
//! to the syscall layer so the crate stays host-testable and `unsafe`-free.

use crate::{io, rt};

/// Maximum hostname length (`HOST_NAME_MAX`).
pub const HOSTNAME_MAX: usize = 64;

/// A filesystem mount requested by the plan.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MountSpec {
    /// Device or pseudo-device name.
    pub source: &'static str,
    /// Absolute mount point.
    pub target: &'static str,
    /// Filesystem type, e.g. `proc`.
    pub fstype: &'static str,
    /// `MS_*` flags.
    pub flags: u64,
}

/// Declarative description of the first-boot environment.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InitPlan {
    /// Hostname to set.
    pub hostname: &'static str,
    /// Absolute path of the shell.
    pub shell: &'static str,
    /// Arguments passed to the shell (`argv[0]` included by the caller).
    pub shell_args: &'static [&'static str],
    /// Mounts performed before starting the shell.
    pub mounts: &'static [MountSpec],
    /// Whether `init` should spawn the shell.
    pub start_shell: bool,
}

const DEFAULT_MOUNTS: [MountSpec; 4] = [
    MountSpec {
        source: "proc",
        target: "/proc",
        fstype: "proc",
        flags: 0,
    },
    MountSpec {
        source: "sysfs",
        target: "/sys",
        fstype: "sysfs",
        flags: 0,
    },
    MountSpec {
        source: "devtmpfs",
        target: "/dev",
        fstype: "devtmpfs",
        flags: 0,
    },
    MountSpec {
        source: "tmpfs",
        target: "/tmp",
        fstype: "tmpfs",
        flags: 0,
    },
];

impl InitPlan {
    /// Plan used by kernel v1: hostname `kernel`, `/bin/sh`, basic pseudo-filesystems.
    pub const DEFAULT: Self = Self {
        hostname: "kernel",
        shell: "/bin/sh",
        shell_args: &["-i"],
        mounts: &DEFAULT_MOUNTS,
        start_shell: true,
    };

    /// Validate the plan before any privileged operation runs.
    pub fn validate(&self) -> Result<(), InitError> {
        if self.hostname.is_empty() {
            return Err(InitError::EmptyHostname);
        }
        if self.hostname.len() > HOSTNAME_MAX {
            return Err(InitError::HostnameTooLong);
        }
        if !self
            .hostname
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '.' || c == '_')
        {
            return Err(InitError::InvalidHostname);
        }

        if self.shell.is_empty() {
            return Err(InitError::EmptyShell);
        }
        if !self.shell.starts_with('/') {
            return Err(InitError::RelativeShell);
        }

        for (index, mount) in self.mounts.iter().enumerate() {
            if mount.source.is_empty() {
                return Err(InitError::EmptyMountSource { index });
            }
            if mount.fstype.is_empty() {
                return Err(InitError::EmptyFilesystemType { index });
            }
            if !mount.target.starts_with('/') {
                return Err(InitError::InvalidMountTarget { index });
            }
            for (other, previous) in self.mounts[..index].iter().enumerate() {
                if previous.target == mount.target {
                    return Err(InitError::DuplicateMountTarget {
                        index,
                        first: other,
                    });
                }
            }
        }

        Ok(())
    }
}

/// Errors from plan validation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InitError {
    EmptyHostname,
    HostnameTooLong,
    InvalidHostname,
    EmptyShell,
    RelativeShell,
    EmptyMountSource { index: usize },
    EmptyFilesystemType { index: usize },
    InvalidMountTarget { index: usize },
    DuplicateMountTarget { index: usize, first: usize },
}

/// Run the non-privileged part of the plan.
///
/// The skeleton validates the plan and returns; mounting, `sethostname` and
/// `execve` are future syscall-layer steps and are not faked here.
pub fn run(plan: &InitPlan) -> Result<(), InitError> {
    plan.validate()?;
    Ok(())
}

/// Entry point for PID 1.
///
/// Exits with status 0 on success and 1 after reporting a validation error.
pub fn init_main() -> ! {
    match run(&InitPlan::DEFAULT) {
        Ok(()) => rt::exit(0),
        Err(error) => {
            io::eprint(format_args!("kernel-init: invalid plan: {error:?}\n"));
            rt::exit(1)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_plan_is_valid() {
        let plan = InitPlan::DEFAULT;
        assert_eq!(plan.validate(), Ok(()));
        assert_eq!(plan.hostname, "kernel");
        assert_eq!(plan.shell, "/bin/sh");
        assert!(plan.start_shell);
        assert_eq!(plan.mounts.len(), 4);
        assert_eq!(run(&plan), Ok(()));
    }

    #[test]
    fn rejects_invalid_hostname() {
        let mut plan = InitPlan::DEFAULT;
        plan.hostname = "";
        assert_eq!(plan.validate(), Err(InitError::EmptyHostname));

        plan.hostname = "bad/host";
        assert_eq!(plan.validate(), Err(InitError::InvalidHostname));

        plan.hostname = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
        assert_eq!(plan.validate(), Err(InitError::HostnameTooLong));
    }

    #[test]
    fn rejects_relative_shell() {
        let mut plan = InitPlan::DEFAULT;
        plan.shell = "bin/sh";
        assert_eq!(plan.validate(), Err(InitError::RelativeShell));

        plan.shell = "";
        assert_eq!(plan.validate(), Err(InitError::EmptyShell));
    }

    #[test]
    fn rejects_bad_mounts() {
        const BAD: [MountSpec; 1] = [MountSpec {
            source: "",
            target: "proc",
            fstype: "proc",
            flags: 0,
        }];
        let plan = InitPlan {
            mounts: &BAD,
            ..InitPlan::DEFAULT
        };
        assert_eq!(
            plan.validate(),
            Err(InitError::EmptyMountSource { index: 0 })
        );

        const RELATIVE: [MountSpec; 1] = [MountSpec {
            source: "proc",
            target: "proc",
            fstype: "proc",
            flags: 0,
        }];
        let plan = InitPlan {
            mounts: &RELATIVE,
            ..InitPlan::DEFAULT
        };
        assert_eq!(
            plan.validate(),
            Err(InitError::InvalidMountTarget { index: 0 })
        );
    }

    #[test]
    fn rejects_duplicate_mount_targets() {
        const DUPLICATED: [MountSpec; 2] = [
            MountSpec {
                source: "proc",
                target: "/proc",
                fstype: "proc",
                flags: 0,
            },
            MountSpec {
                source: "other",
                target: "/proc",
                fstype: "tmpfs",
                flags: 0,
            },
        ];
        let plan = InitPlan {
            mounts: &DUPLICATED,
            ..InitPlan::DEFAULT
        };
        assert_eq!(
            plan.validate(),
            Err(InitError::DuplicateMountTarget { index: 1, first: 0 })
        );
    }
}
