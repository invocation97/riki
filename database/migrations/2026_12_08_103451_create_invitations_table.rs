use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("invitations", |table| {
            table.id();
            table.string("email").index();
            table.string("role").default("member");
            table.string("token_hash").unique();
            table
                .foreign_id("invited_by_id")
                .references("users")
                .cascade_on_delete();
            table.timestamp("expires_at");
            table.timestamp("accepted_at").nullable();
            table.timestamps();
        })
        .await
}
