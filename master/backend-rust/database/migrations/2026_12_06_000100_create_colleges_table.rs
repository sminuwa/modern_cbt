use laravel::db::AnyTransaction;

/// M0 colleges table aligned with PHP Master `colleges` (subset; branding/settings JSON later).
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("colleges", |table| {
            table.uuid("id").primary();
            table.string("code").length(32).unique();
            table.string("name");
            table.string("slug").unique();
            table.string("status").length(32).default("active");
            table.string("short_name").nullable();
            table.string("email").nullable();
            table.string("phone").nullable();
            table.string("website").nullable();
            table.string("country").nullable();
            table.string("city").nullable();
            table.text("address").nullable();
            table.timestamps();
        })
        .await
}
