use laravel::db::AnyTransaction;

/// M3 question bank tables (Phase 06 / PHP `2026_12_05_200000` parity).
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("question_banks", |table| {
            table.uuid("id").primary();
            table.uuid("college_id").index();
            table.uuid("department_id").nullable().index();
            table.uuid("course_id").nullable().index();
            table.string("code").length(64);
            table.string("name");
            table.text("description").nullable();
            table.string("status").length(32).default("active");
            table.timestamps();
            table.unique(["college_id", "code"]);
        })
        .await?;

    tx.schema()
        .create("question_topics", |table| {
            table.uuid("id").primary();
            table.uuid("college_id").index();
            table.uuid("bank_id").nullable().index();
            table.uuid("course_id").nullable().index();
            table.uuid("parent_id").nullable().index();
            table.string("code").length(64).nullable();
            table.string("name");
            table.string("status").length(32).default("active");
            table.timestamps();
            table.index(["college_id", "name"]);
        })
        .await?;

    tx.schema()
        .create("question_tags", |table| {
            table.uuid("id").primary();
            table.uuid("college_id").index();
            table.string("name");
            table.string("slug").length(120);
            table.timestamps();
            table.unique(["college_id", "slug"]);
        })
        .await?;

    tx.schema()
        .create("questions", |table| {
            table.uuid("id").primary();
            table.uuid("college_id").index();
            table.uuid("bank_id").index();
            table.uuid("department_id").nullable().index();
            table.uuid("course_id").nullable().index();
            table.uuid("topic_id").nullable().index();
            table.uuid("root_question_id").nullable().index();
            table.big_integer("author_user_id").nullable().index();
            table.big_integer("reviewed_by").nullable().index();
            table.string("type").length(32);
            table.long_text("stem");
            table.string("stem_format").length(16).default("html");
            table.decimal("marks", 8, 2).default(1);
            table.string("difficulty").length(16).default("medium");
            table.long_text("explanation").nullable();
            table.string("status").length(32).default("draft");
            table.integer("version").unsigned().default(1);
            table.boolean("is_latest").default(true);
            table.boolean("is_locked").default(false);
            table.timestamp("reviewed_at").nullable();
            table.jsonb("meta").nullable();
            table.timestamps();
            table.index(["college_id", "status", "type"]);
            table.index(["college_id", "bank_id", "is_latest"]);
            table.index(["root_question_id", "version"]);
        })
        .await?;

    tx.schema()
        .create("question_options", |table| {
            table.uuid("id").primary();
            table.uuid("question_id").index();
            table.string("label").length(16).nullable();
            table.long_text("content");
            table.small_integer("sort_order").unsigned().default(0);
            table.boolean("is_correct").default(false);
            table.timestamps();
            table.index(["question_id", "sort_order"]);
        })
        .await?;

    tx.schema()
        .create("question_answers", |table| {
            table.uuid("id").primary();
            table.uuid("question_id").unique();
            table.jsonb("payload");
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("question_tag", |table| {
            table.uuid("question_id");
            table.uuid("question_tag_id");
            table.primary(["question_id", "question_tag_id"]);
        })
        .await?;

    tx.schema()
        .create("question_media", |table| {
            table.uuid("id").primary();
            table.uuid("question_id").index();
            table.string("disk").length(32).default("public");
            table.string("path");
            table.string("url").nullable();
            table.string("mime").length(120).nullable();
            table.string("alt").nullable();
            table.small_integer("sort_order").unsigned().default(0);
            table.timestamps();
        })
        .await
}
