use laravel::db::AnyTransaction;

/// Semesters are identified by name and sequence; short codes are unused.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("semesters", |table| {
            table.drop_unique(["college_id", "code"]);
            table.drop_column("code");
        })
        .await?;

    Ok(())
}
