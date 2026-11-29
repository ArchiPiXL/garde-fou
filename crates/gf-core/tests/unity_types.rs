//! Unit tests for Unity, `VRChat`, `ShaderLab`, 3D Asset violation types and `.gitignore` sections.

use gf_core::gitignore_unity::unity_and_3d_sections;
use gf_core::unity_violations::{
    Asset3dViolation, ShaderViolation, UnityDepViolation, UnityEcosystemViolation, UnityViolation,
    VrChatViolation,
};
use gf_core::{FrameworkId, ProjectContext, WorkspaceArchetype};

#[test]
fn unity_and_3d_gitignore_sections_cover_all_combinations() {
    let empty = ProjectContext::default();
    assert_eq!(unity_and_3d_sections(&empty), [None, None, None]);

    let asset3d = ProjectContext {
        archetype: WorkspaceArchetype::Asset3d,
        ..Default::default()
    };
    let s3d = unity_and_3d_sections(&asset3d);
    assert!(s3d[0].is_none());
    assert!(s3d[1].is_none());
    assert_eq!(s3d[2].map(|(t, _)| t), Some("3D Authoring Backups"));

    let mut unity = ProjectContext::default();
    unity.frameworks.insert(FrameworkId::Unity);
    let su = unity_and_3d_sections(&unity);
    assert_eq!(su[0].map(|(t, _)| t), Some("Unity"));
    assert!(su[1].is_none());
    assert_eq!(su[2].map(|(t, _)| t), Some("3D Authoring Backups"));

    let mut upm = ProjectContext::default();
    upm.frameworks.insert(FrameworkId::UnityPackage);
    assert_eq!(
        unity_and_3d_sections(&upm)[0].map(|(t, _)| t),
        Some("Unity")
    );

    let mut vrc = ProjectContext::default();
    vrc.frameworks.insert(FrameworkId::VrChat);
    let sv = unity_and_3d_sections(&vrc);
    assert_eq!(sv[0].map(|(t, _)| t), Some("Unity"));
    assert_eq!(sv[1].map(|(t, _)| t), Some("VRChat"));
    assert_eq!(sv[2].map(|(t, _)| t), Some("3D Authoring Backups"));
}

#[test]
fn unity_violation_codes_and_remediations_are_canonical() {
    let cases = [
        (UnityViolation::MissingMeta, "UNITY-MISSING-META"),
        (UnityViolation::OrphanMeta, "UNITY-ORPHAN-META"),
        (
            UnityViolation::DuplicateOrInvalidGuid,
            "UNITY-DUPLICATE-OR-INVALID-GUID",
        ),
        (UnityViolation::AsmdefHygiene, "UNITY-ASMDEF-HYGIENE"),
        (
            UnityViolation::EditorLeakInRuntime,
            "UNITY-EDITOR-LEAK-IN-RUNTIME",
        ),
        (
            UnityViolation::NullCoalescingOnObject,
            "UNITY-NULL-COALESCING-ON-OBJECT",
        ),
        (
            UnityViolation::ExpensiveCallInHotLoop,
            "UNITY-EXPENSIVE-CALL-IN-HOT-LOOP",
        ),
        (
            UnityViolation::TagStringEquality,
            "UNITY-TAG-STRING-EQUALITY",
        ),
        (UnityViolation::EmptyMessage, "UNITY-EMPTY-MESSAGE"),
        (UnityViolation::NewMonoBehaviour, "UNITY-NEW-MONOBEHAVIOUR"),
    ];
    for (v, expected) in cases {
        assert_eq!(v.code(), expected);
        assert!(v.remediation().len() > 20);
        let wrapped = UnityEcosystemViolation::Unity(v);
        assert_eq!(wrapped.code(), expected);
        assert_eq!(wrapped.remediation(), v.remediation());
    }
}

#[test]
fn vrchat_and_shader_violation_codes_are_canonical() {
    let vrc_cases = [
        (
            VrChatViolation::ClassFileMismatch,
            "UDON-CLASS-FILE-MISMATCH",
        ),
        (VrChatViolation::MissingSyncMode, "UDON-MISSING-SYNC-MODE"),
        (
            VrChatViolation::ForbiddenCsharpConstruct,
            "UDON-FORBIDDEN-CSHARP-CONSTRUCT",
        ),
        (
            VrChatViolation::SyncedWithoutSerializationOrOwner,
            "UDON-SYNCED-WITHOUT-SERIALIZATION-OR-OWNER",
        ),
    ];
    for (v, expected) in vrc_cases {
        assert_eq!(v.code(), expected);
        assert!(v.remediation().len() > 20);
        let wrapped = UnityEcosystemViolation::VrChat(v);
        assert_eq!(wrapped.code(), expected);
        assert_eq!(wrapped.remediation(), v.remediation());
    }

    let shader_cases = [
        (ShaderViolation::UnbalancedBlock, "SHADER-UNBALANCED-BLOCK"),
        (ShaderViolation::BrokenInclude, "SHADER-BROKEN-INCLUDE"),
        (
            ShaderViolation::VrMissingSinglePassInstanced,
            "SHADER-VR-MISSING-SINGLE-PASS-INSTANCED",
        ),
        (
            ShaderViolation::UnnamedGrabPassOrKeywordBloat,
            "SHADER-UNNAMED-GRABPASS-OR-KEYWORD-BLOAT",
        ),
    ];
    for (v, expected) in shader_cases {
        assert_eq!(v.code(), expected);
        assert!(v.remediation().len() > 20);
        let wrapped = UnityEcosystemViolation::Shader(v);
        assert_eq!(wrapped.code(), expected);
        assert_eq!(wrapped.remediation(), v.remediation());
    }
}

#[test]
fn asset3d_and_dep_violation_codes_are_canonical() {
    let asset_cases = [
        (
            Asset3dViolation::BackupOrTempCommitted,
            "ASSET3D-BACKUP-OR-TEMP-COMMITTED",
        ),
        (
            Asset3dViolation::MissingGitLfsTracking,
            "ASSET3D-MISSING-GIT-LFS-TRACKING",
        ),
    ];
    for (v, expected) in asset_cases {
        assert_eq!(v.code(), expected);
        assert!(v.remediation().len() > 20);
        let wrapped = UnityEcosystemViolation::Asset3d(v);
        assert_eq!(wrapped.code(), expected);
        assert_eq!(wrapped.remediation(), v.remediation());
    }

    let dep_cases = [
        (
            UnityDepViolation::BrokenLocalPath,
            "UNITY-DEP-BROKEN-LOCAL-PATH",
        ),
        (
            UnityDepViolation::VersionDriftOrCycle,
            "UNITY-DEP-VERSION-DRIFT-OR-CYCLE",
        ),
        (
            UnityDepViolation::CrossPackageGuidCollision,
            "UNITY-DEP-CROSS-PACKAGE-GUID-COLLISION",
        ),
    ];
    for (v, expected) in dep_cases {
        assert_eq!(v.code(), expected);
        assert!(v.remediation().len() > 20);
        let wrapped = UnityEcosystemViolation::UnityDep(v);
        assert_eq!(wrapped.code(), expected);
        assert_eq!(wrapped.remediation(), v.remediation());
    }
}
