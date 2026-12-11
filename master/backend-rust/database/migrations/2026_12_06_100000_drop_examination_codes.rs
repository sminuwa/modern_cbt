use laravel::db::AnyTransaction;

/// Examinations are identified by title (and course/session context); short codes are unused.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("examinations", |table| {
            table.drop_unique(["college_id", "code"]);
            table.drop_column("code");
        })
        .await?;

    Ok(())
}
