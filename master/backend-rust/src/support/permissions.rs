//! Canonical Master permission catalog (parity with PHP `App\Support\Permissions`).

pub const ALL: &[&str] = &[
    "colleges.manage",
    "users.manage",
    "academic.manage",
    "candidates.manage",
    "questions.create",
    "questions.review",
    "exams.create",
    "exams.edit",
    "exams.submit",
    "exams.review",
    "exams.approve",
    "exams.publish",
    "centres.manage",
    "results.view",
    "results.approve",
];

pub struct PermissionDef {
    pub slug: &'static str,
    pub name: &'static str,
    pub group: &'static str,
}

pub fn definitions() -> &'static [PermissionDef] {
    &[
        PermissionDef {
            slug: "colleges.manage",
            name: "Manage colleges",
            group: "colleges",
        },
        PermissionDef {
            slug: "users.manage",
            name: "Manage users",
            group: "users",
        },
        PermissionDef {
            slug: "academic.manage",
            name: "Manage academic structure",
            group: "academic",
        },
        PermissionDef {
            slug: "candidates.manage",
            name: "Manage candidates",
            group: "academic",
        },
        PermissionDef {
            slug: "questions.create",
            name: "Create questions",
            group: "questions",
        },
        PermissionDef {
            slug: "questions.review",
            name: "Review questions",
            group: "questions",
        },
        PermissionDef {
            slug: "exams.create",
            name: "Create examinations",
            group: "exams",
        },
        PermissionDef {
            slug: "exams.edit",
            name: "Edit examinations",
            group: "exams",
        },
        PermissionDef {
            slug: "exams.submit",
            name: "Submit examinations",
            group: "exams",
        },
        PermissionDef {
            slug: "exams.review",
            name: "Review examinations",
            group: "exams",
        },
        PermissionDef {
            slug: "exams.approve",
            name: "Approve examinations",
            group: "exams",
        },
        PermissionDef {
            slug: "exams.publish",
            name: "Publish examinations",
            group: "exams",
        },
        PermissionDef {
            slug: "centres.manage",
            name: "Manage centres",
            group: "centres",
        },
        PermissionDef {
            slug: "results.view",
            name: "View results",
            group: "results",
        },
        PermissionDef {
            slug: "results.approve",
            name: "Approve results",
            group: "results",
        },
    ]
}
