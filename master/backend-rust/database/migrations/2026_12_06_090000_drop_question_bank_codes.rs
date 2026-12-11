use laravel::db::AnyTransaction;

/// Question banks are identified by name; short codes are not used operationally.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("question_banks", |table| {
            table.drop_unique(["college_id", "code"]);
            table.drop_column("code");
        })
        .await?;

    Ok(())
}
