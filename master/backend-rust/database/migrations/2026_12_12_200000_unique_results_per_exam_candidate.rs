use laravel::db::AnyTransaction;

/// One official result per candidate per examination (not per package version).
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    // Keep published > approved > provisional, then latest scored_at.
    tx.query(
        r#"
        DELETE FROM examination_results AS er
        USING (
            SELECT id,
                   ROW_NUMBER() OVER (
                       PARTITION BY examination_id, candidate_number
                       ORDER BY
                           CASE status
                               WHEN 'published' THEN 3
                               WHEN 'approved' THEN 2
                               ELSE 1
                           END DESC,
                           scored_at DESC,
                           raw_score DESC,
                           created_at DESC NULLS LAST
                   ) AS rn
            FROM examination_results
        ) AS ranked
        WHERE er.id = ranked.id
          AND ranked.rn > 1
        "#,
    )
    .unprepared()
    .await?;

    tx.schema()
        .alter("examination_results", |table| {
            table.drop_unique(["package_id", "candidate_number"]);
        })
        .await?;

    tx.schema()
        .alter("examination_results", |table| {
            table.unique(["examination_id", "candidate_number"]);
        })
        .await?;

    Ok(())
}
