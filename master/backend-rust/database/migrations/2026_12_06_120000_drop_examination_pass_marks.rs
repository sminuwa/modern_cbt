use laravel::db::AnyTransaction;

/// CBT records scores only; pass/fail cut-offs belong outside this platform.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("examinations", |table| {
            table.drop_column("pass_marks");
        })
        .await?;

    Ok(())
}
