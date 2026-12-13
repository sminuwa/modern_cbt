use laravel::db::AnyTransaction;

/// Phase 18 — examination results (Master-side scoring from centre submissions).
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("examination_results", |table| {
            table.uuid("id").primary();
            table.uuid("college_id").index();
            table.uuid("examination_id").index();
            table.uuid("package_id").index();
            table.uuid("centre_id").nullable().index();
            table.string("candidate_number").length(64);
            table.string("candidate_name").nullable();
            table.string("attempt_status").length(32).default("submitted");
            table.decimal("raw_score", 10, 2).default(0);
            table.decimal("total_marks", 10, 2).default(0);
            table.decimal("percentage", 8, 2).nullable();
            table.boolean("pass").nullable();
            table.string("grade").nullable();
            table.string("status").length(32).default("provisional");
            table.jsonb("answers");
            table.jsonb("question_scores");
            table.jsonb("marked_for_review").nullable();
            table.string("scoring_version").length(16).default("1");
            table.timestamp("scored_at");
            table.timestamp("approved_at").nullable();
            table.big_integer("approved_by").nullable().index();
            table.timestamp("published_at").nullable();
            table.big_integer("published_by").nullable().index();
            table.uuid("inbound_event_id").nullable().index();
            table.timestamps();
            table.unique(["package_id", "candidate_number"]);
            table.index(["college_id", "examination_id", "status"]);
            table.index(["college_id", "candidate_number"]);
        })
        .await
}
