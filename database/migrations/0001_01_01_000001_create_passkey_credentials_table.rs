use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("passkey_credentials", |table| {
            table.id();
            table.big_integer("user_id");
            table.string("credential_id").unique();
            table.text("public_key");
            table.integer("sign_count").default(0);
            table.string("name").nullable();
            table.timestamp("last_used_at").nullable();
            table.timestamps();
        })
        .await
}
