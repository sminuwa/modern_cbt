use laravel::db::AnyTransaction;

/// Faculty and topic no longer use short codes — name is the operator-facing identity.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("faculties", |table| {
            table.drop_unique(["college_id", "code"]);
            table.drop_column("code");
        })
        .await?;

    tx.schema()
        .alter("question_topics", |table| {
            table.drop_column("code");
        })
        .await?;

    Ok(())
}
