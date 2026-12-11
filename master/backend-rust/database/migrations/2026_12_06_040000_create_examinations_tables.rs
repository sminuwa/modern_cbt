use laravel::db::AnyTransaction;

/// M4 examinations + workflow + packages (Phase 07–08 / PHP 210000+220000 parity).
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("colleges", |table| {
            table.jsonb("settings").nullable();
        })
        .await?;

    tx.schema()
        .create("examinations", |table| {
            table.uuid("id").primary();
            table.uuid("college_id").index();
            table.uuid("course_id").nullable().index();
            table.uuid("department_id").nullable().index();
            table.uuid("session_id").nullable().index();
            table.uuid("semester_id").nullable().index();
            table.string("code").length(64);
            table.string("title");
            table.text("description").nullable();
            table.long_text("instructions").nullable();
            table.integer("duration_minutes").unsigned().default(60);
            table.timestamp("starts_at").nullable();
            table.timestamp("ends_at").nullable();
            table.decimal("total_marks", 10, 2).default(0);
            table.decimal("pass_marks", 10, 2).nullable();
            table.boolean("negative_marking").default(false);
            table.decimal("negative_mark_value", 8, 2).default(0);
            table.small_integer("attempt_limit").unsigned().default(1);
            table.boolean("shuffle_questions").default(false);
            table.boolean("shuffle_options").default(false);
            table.string("status").length(32).default("draft");
            table.string("return_reason").nullable();
            table.text("review_notes").nullable();
            table.big_integer("created_by").nullable().index();
            table.big_integer("updated_by").nullable().index();
            table.big_integer("reviewed_by").nullable().index();
            table.timestamp("reviewed_at").nullable();
            table.big_integer("approved_by").nullable().index();
            table.timestamp("approved_at").nullable();
            table.big_integer("published_by").nullable().index();
            table.timestamp("published_at").nullable();
            table.string("published_version").length(32).nullable();
            table.string("content_sha256").length(64).nullable();
            table.jsonb("eligibility").nullable();
            table.jsonb("assigned_centres").nullable();
            table.jsonb("meta").nullable();
            table.timestamps();
            table.unique(["college_id", "code"]);
            table.index(["college_id", "status"]);
            table.index(["college_id", "course_id", "session_id"]);
        })
        .await?;

    tx.schema()
        .create("examination_sections", |table| {
            table.uuid("id").primary();
            table.uuid("examination_id").index();
            table.string("title");
            table.text("instructions").nullable();
            table.small_integer("sort_order").unsigned().default(0);
            table.decimal("marks", 10, 2).nullable();
            table.boolean("shuffle_questions").default(false);
            table.boolean("shuffle_options").default(false);
            table.timestamps();
            table.index(["examination_id", "sort_order"]);
        })
        .await?;

    tx.schema()
        .create("examination_items", |table| {
            table.uuid("id").primary();
            table.uuid("examination_id").index();
            table.uuid("section_id").nullable().index();
            table.uuid("question_id").index();
            table.small_integer("sort_order").unsigned().default(0);
            table.decimal("marks", 8, 2).nullable();
            table.timestamps();
            table.unique(["examination_id", "question_id"]);
            table.index(["examination_id", "section_id", "sort_order"]);
        })
        .await?;

    tx.schema()
        .create("examination_pools", |table| {
            table.uuid("id").primary();
            table.uuid("examination_id").index();
            table.uuid("section_id").nullable().index();
            table.uuid("bank_id").nullable().index();
            table.uuid("topic_id").nullable().index();
            table.string("difficulty").length(16).nullable();
            table.small_integer("pick_count").unsigned().default(1);
            table.decimal("marks_each", 8, 2).nullable();
            table.string("title").nullable();
            table.jsonb("filters").nullable();
            table.small_integer("sort_order").unsigned().default(0);
            table.timestamps();
            table.index(["examination_id", "section_id"]);
        })
        .await?;

    tx.schema()
        .create("examination_packages", |table| {
            table.uuid("id").primary();
            table.uuid("college_id").index();
            table.uuid("examination_id").index();
            table.string("version").length(32);
            table.string("status").length(32).default("ready");
            table.string("title");
            table.integer("duration_minutes").unsigned();
            table.integer("item_count").unsigned().default(0);
            table.boolean("candidate_safe").default(true);
            table.string("content_sha256").length(64);
            table.jsonb("manifest");
            table.jsonb("signature");
            table.jsonb("payload");
            table.jsonb("assigned_centres").nullable();
            table.big_integer("created_by").nullable().index();
            table.timestamp("distributed_at").nullable();
            table.timestamps();
            table.unique(["examination_id", "version"]);
            table.index(["college_id", "status"]);
        })
        .await?;

    tx.schema()
        .create("examination_workflow_events", |table| {
            table.uuid("id").primary();
            table.uuid("college_id").index();
            table.uuid("examination_id").index();
            table.big_integer("actor_user_id").nullable().index();
            table.string("from_status").length(32).nullable();
            table.string("to_status").length(32);
            table.string("action").length(64);
            table.text("notes").nullable();
            table.jsonb("meta").nullable();
            table.timestamps();
            table.index(["examination_id", "created_at"]);
        })
        .await
}
