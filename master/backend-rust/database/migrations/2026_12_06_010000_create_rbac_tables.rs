use laravel::db::AnyTransaction;

/// M1 tenancy + RBAC tables aligned with PHP Master Phase 04.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("departments", |table| {
            table.uuid("id").primary();
            table.uuid("college_id").index();
            table.string("code").length(64);
            table.string("name");
            table.timestamps();
            table.unique(["college_id", "code"]);
        })
        .await?;

    tx.schema()
        .create("courses", |table| {
            table.uuid("id").primary();
            table.uuid("college_id").index();
            table.uuid("department_id").nullable().index();
            table.string("code").length(64);
            table.string("name");
            table.timestamps();
            table.unique(["college_id", "code"]);
        })
        .await?;

    tx.schema()
        .create("college_user", |table| {
            table.uuid("id").primary();
            table.uuid("college_id").index();
            table.big_integer("user_id").index();
            table.string("status").length(32).default("active");
            table.string("staff_number").nullable();
            table.timestamps();
            table.unique(["college_id", "user_id"]);
        })
        .await?;

    tx.schema()
        .create("permissions", |table| {
            table.uuid("id").primary();
            table.string("name");
            table.string("slug").unique();
            table.string("group").nullable();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("roles", |table| {
            table.uuid("id").primary();
            table.uuid("college_id").nullable().index();
            table.string("name");
            table.string("slug");
            table.boolean("is_system").default(false);
            table.timestamps();
            table.unique(["college_id", "slug"]);
        })
        .await?;

    tx.schema()
        .create("permission_role", |table| {
            table.uuid("permission_id");
            table.uuid("role_id");
            table.primary(["permission_id", "role_id"]);
        })
        .await?;

    tx.schema()
        .create("college_user_role", |table| {
            table.uuid("id").primary();
            table.uuid("college_user_id").index();
            table.uuid("role_id").index();
            table.uuid("department_id").nullable().index();
            table.uuid("course_id").nullable().index();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("audit_logs", |table| {
            table.uuid("id").primary();
            table.big_integer("actor_user_id").nullable().index();
            table.uuid("college_id").nullable().index();
            table.string("action");
            table.string("subject_type").nullable();
            table.string("subject_id").nullable();
            table.jsonb("meta").nullable();
            table.string("ip_address").length(45).nullable();
            table.text("user_agent").nullable();
            table.timestamps();
            table.index(["college_id", "created_at"]);
            table.index(["action", "created_at"]);
        })
        .await
}
