// Comandos
use crate::data::insultos::get_insulto;
use poise::serenity_prelude as serenity;


pub struct Data {}
type Error = Box<dyn std::error::Error + Send + Sync>;
type Context<'a> = poise::Context<'a, Data, Error>;

///Responde Pong!
#[poise::command(slash_command)]
pub async fn ping(ctx: Context<'_>) -> Result<(), Error> {
    let start = std::time::Instant::now();
    let msg = ctx.say("Calculando ping...").await?;
    let ping = start.elapsed().as_millis();

    msg.edit(
        ctx,
        poise::CreateReply::default().content(format!("Pong! Latencia: {}ms", ping)),
    )
    .await?;

    Ok(())
}

///Insulta a un usuario
#[poise::command(slash_command)]
pub async fn insultar(
    ctx: Context<'_>,
    #[description = "Selecciona un usuario"] user: serenity::User,
) -> Result<(), Error> {

    let insulto = get_insulto();
    let msg = insulto.replace("{user}", &user.to_string());

    ctx.say(format!("{}",msg)).await?;
    
    Ok(())
}

///Tira un dado imaginario de 2 a 100 caras
#[poise::command(slash_command)]
pub async fn dado(
    ctx: Context<'_>,
    #[description = "Cantidad de lados (Por defecto son 6)"]
    #[min = 2]
    #[max = 100]
    caras: Option<u8>,
) -> Result<(), Error> {
    let dado = caras.unwrap_or(6);

    let res = rand::random_range(1..dado);

    let msg = ctx
        .say(format!("El 🎲**D{}** ha sido lanzado...!!", dado))
        .await?;

    tokio::time::sleep(std::time::Duration::from_secs(2)).await;

    msg.edit(
        ctx,
        poise::CreateReply::default().content(format!("...ha salido **{}**!!", res)),
    )
    .await?;

    Ok(())
}
