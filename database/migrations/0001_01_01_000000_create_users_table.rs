use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("users", |table| {
            table.id();
            table.string("name");
            table.string("email").unique();
            table.timestamp("email_verified_at").nullable();
            table.string("password");
            table.remember_token();
            table.timestamps();

            // Le pont entre le compte applicatif et le domaine. Le domaine ne
            // connait pas la notion d'utilisateur : il ne manipule qu'un
            // AttendeeId opaque, et c'est ici qu'un compte en recoit un. Meme
            // colonne et meme role dans les versions Go, Symfony et Quarkus,
            // pour qu'une base puisse etre lue par n'importe laquelle.
            table.string("attendee_id").length(36).unique();
        })
        .await?;

    tx.schema()
        .create("sessions", |table| {
            table.string("id").primary();
            table.big_integer("user_id").nullable().index();
            table.string("ip_address").length(45).nullable();
            table.text("user_agent").nullable();
            table.long_text("payload");
            table.timestamp("last_activity").index();
        })
        .await
}
