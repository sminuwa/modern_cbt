use laravel::db::AnyTransaction;

/// M2 academic structure + candidates + registrations (Phase 05 parity).
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("faculties", |table| {
            table.uuid("id").primary();
            table.uuid("college_id").index();
            table.string("code").length(64);
            table.string("name");
            table.string("status").length(32).default("active");
            table.timestamps();
            table.unique(["college_id", "code"]);
        })
        .await?;

    tx.schema()
        .create("schools", |table| {
            table.uuid("id").primary();
            table.uuid("college_id").index();
            table.uuid("faculty_id").nullable().index();
            table.string("code").length(64);
            table.string("name");
            table.string("status").length(32).default("active");
            table.timestamps();
            table.unique(["college_id", "code"]);
        })
        .await?;

    tx.schema()
        .alter("departments", |table| {
            table.uuid("faculty_id").nullable().index();
            table.uuid("school_id").nullable().index();
            table.string("status").length(32).default("active");
        })
        .await?;

    tx.schema()
        .create("programmes", |table| {
            table.uuid("id").primary();
            table.uuid("college_id").index();
            table.uuid("department_id").nullable().index();
            table.string("code").length(64);
            table.string("name");
            table.string("award").length(64).nullable();
            table.tiny_integer("duration_years").unsigned().nullable();
            table.string("status").length(32).default("active");
            table.timestamps();
            table.unique(["college_id", "code"]);
        })
        .await?;

    tx.schema()
        .create("academic_sessions", |table| {
            table.uuid("id").primary();
            table.uuid("college_id").index();
            table.string("code").length(32);
            table.string("name");
            table.date("starts_on").nullable();
            table.date("ends_on").nullable();
            table.boolean("is_current").default(false);
            table.string("status").length(32).default("active");
            table.timestamps();
            table.unique(["college_id", "code"]);
        })
        .await?;

    tx.schema()
        .create("semesters", |table| {
            table.uuid("id").primary();
            table.uuid("college_id").index();
            table.string("code").length(32);
            table.string("name");
            table.tiny_integer("sequence").unsigned().default(1);
            table.string("status").length(32).default("active");
            table.timestamps();
            table.unique(["college_id", "code"]);
        })
        .await?;

    tx.schema()
        .create("academic_levels", |table| {
            table.uuid("id").primary();
            table.uuid("college_id").index();
            table.string("code").length(32);
            table.string("name");
            table.small_integer("sequence").unsigned().default(100);
            table.string("status").length(32).default("active");
            table.timestamps();
            table.unique(["college_id", "code"]);
        })
        .await?;

    tx.schema()
        .alter("courses", |table| {
            table.uuid("programme_id").nullable().index();
            table.uuid("level_id").nullable().index();
            table.uuid("semester_id").nullable().index();
            table.tiny_integer("credit_units").unsigned().nullable();
            table.string("status").length(32).default("active");
        })
        .await?;

    tx.schema()
        .create("candidates", |table| {
            table.uuid("id").primary();
            table.uuid("college_id").index();
            table.uuid("department_id").nullable().index();
            table.uuid("programme_id").nullable().index();
            table.uuid("level_id").nullable().index();
            table.uuid("entry_session_id").nullable().index();
            table.string("candidate_number").length(64);
            table.string("candidate_type").length(32).default("student");
            table.string("first_name");
            table.string("last_name");
            table.string("other_names").nullable();
            table.string("email").nullable();
            table.string("phone").length(50).nullable();
            table.string("gender").length(16).nullable();
            table.string("status").length(32).default("active");
            table.jsonb("meta").nullable();
            table.timestamps();
            table.unique(["college_id", "candidate_number"]);
            table.index(["college_id", "status"]);
            table.index(["college_id", "candidate_type"]);
        })
        .await?;

    tx.schema()
        .create("candidate_enrolments", |table| {
            table.uuid("id").primary();
            table.uuid("college_id").index();
            table.uuid("candidate_id").index();
            table.uuid("programme_id").index();
            table.uuid("session_id").index();
            table.uuid("level_id").nullable().index();
            table.string("status").length(32).default("active");
            table.timestamps();
            table.unique(["candidate_id", "programme_id", "session_id"]);
        })
        .await?;

    tx.schema()
        .create("registrations", |table| {
            table.uuid("id").primary();
            table.uuid("college_id").index();
            table.uuid("candidate_id").index();
            table.string("mode").length(32).default("course");
            table.string("label").nullable();
            table.uuid("examination_id").nullable().index();
            table.uuid("course_id").nullable().index();
            table.uuid("session_id").nullable().index();
            table.uuid("semester_id").nullable().index();
            table.string("status").length(32).default("registered");
            table.timestamp("registered_at").nullable();
            table.jsonb("meta").nullable();
            table.timestamps();
            table.index(["college_id", "mode", "status"]);
            table.index(["college_id", "course_id", "session_id"]);
            table.index(["college_id", "label"]);
        })
        .await?;

    tx.schema()
        .create("lecturer_course_assignments", |table| {
            table.uuid("id").primary();
            table.uuid("college_id").index();
            table.big_integer("user_id").index();
            table.uuid("course_id").index();
            table.uuid("session_id").nullable().index();
            table.uuid("semester_id").nullable().index();
            table.string("status").length(32).default("active");
            table.timestamps();
        })
        .await
}
