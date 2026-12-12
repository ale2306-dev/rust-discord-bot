// Comandos
use crate::data::insultos::get_insulto;
use poise::serenity_prelude as serenity;
use rand::seq::IndexedRandom;
use std::{collections::HashSet, time::Duration};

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

    ctx.say(format!("{}", msg)).await?;

    Ok(())
}

///Di coñete
#[poise::command(slash_command)]
pub async fn coñete(
    ctx: Context<'_>,
)-> Result<(),Error>{
    ctx.say("Coñete")
        .await?;
    Ok(())
}
///Gira una ruleta
#[poise::command(
    slash_command,
    subcommands("opciones", "usuarios"),
    subcommand_required
)]
pub async fn ruleta(ctx: Context<'_>) -> Result<(), Error> {
    Ok(())
}

#[poise::command(slash_command)]
pub async fn opciones(
    ctx: Context<'_>,
    #[description="Escoge entre opciones suministradas por el usuario (Mínimo 2, Máximo 10)"]
    op1: String,
    op2: String,
    op3: Option<String>,
    op4: Option<String>,
    op5: Option<String>,
    op6: Option<String>,
    op7: Option<String>,
    op8: Option<String>,
    op9: Option<String>,
    op10: Option<String>,
) -> Result<(), Error> {
    let mut opciones = vec![op1, op2];
    opciones.extend(
        [op3, op4, op5, op6, op7, op8, op9, op10]
            .into_iter()
            .flatten(),
    );

    let msg = ctx.say("Girando la ruleta...").await?;

    tokio::time::sleep(std::time::Duration::from_secs(2)).await;

    msg.edit(
        ctx,
        poise::CreateReply::default().content(format!(
            "El destino ha elegido... **{}**!!",
            opciones[rand::random_range(0..opciones.len())]
        )),
    )
    .await?;

    Ok(())
}

#[poise::command(slash_command)]
pub async fn usuarios(
    ctx: Context<'_>,
    #[description="Segundos para anotarse (Default: 30s)"]
    #[min=5]
    #[max=300]
    seg: Option<u64>
    ) -> Result<(), Error> {

    let time = seg.unwrap_or(30);
    let autor_id = ctx.author().id;
    let mut users : HashSet<serenity::UserId> = HashSet::new();

    let botones = vec![serenity::CreateActionRow::Buttons(vec![
        serenity::CreateButton::new("ruleta_join")
            .label("Unirse")
            .style(serenity::ButtonStyle::Success),
        serenity::CreateButton::new("ruleta_roll")
            .label("Girar ahora")
            .style(serenity::ButtonStyle::Primary)
    ])];

    let reply = ctx.send(
        poise::CreateReply::default()
            .content(format!(
                "**Ruleta Abierta** ({}s)\nPulsa el botón para participar.\nParticipantes: **0**",time
            ))
            .components(botones)
    ).await?;

    let msg = reply.message().await?;

    while let Some(interaccion)  = msg
        .await_component_interactions(ctx)
        .timeout(Duration::from_secs(time))
        .await
    {
        match interaccion.data.custom_id.as_str() {
            "ruleta_join" => {
                let user_id = interaccion.user.id;
                if !users.insert(user_id){
                    users.remove(&user_id);
                }

                let lista = users
                    .iter()
                    .map(|id| format!("<@{}>",id))
                    .collect::<Vec<_>>()
                    .join(", ");

                interaccion
                    .create_response(
                        ctx,
                        serenity::CreateInteractionResponse::UpdateMessage(
                            serenity::CreateInteractionResponseMessage::default().content(
                                format!(
                                    "**Ruleta abierta** ({}s)\nParticipantes (**{}**): {}",
                                    time,
                                    users.len(),
                                    if lista.is_empty() { "Ninguno" } else { &lista }
                                ),
                            ),
                        ),
                    )
                    .await?;
            }

            "ruleta_roll"=>{
                if interaccion.user.id == autor_id{
                    interaccion
                        .create_response(
                            ctx,serenity::CreateInteractionResponse::Acknowledge)
                        .await?;
                    break;
                }else {
                    interaccion
                        .create_response(
                            ctx, 
                            serenity::CreateInteractionResponse::Message(
                                serenity::CreateInteractionResponseMessage::default()
                                    .content("Solo el usuario que creó la ruleta puede girarla!")
                                    .ephemeral(true),
                            ),
                        )
                        .await?;
                }
            }
            _ => {}
        }
    }

    let ls_final : Vec<serenity::UserId> = users.into_iter().collect();
    let winner = {
        let mut rng = rand::rng();
        ls_final.choose(&mut rng).copied()  
    };

    let msg_final = match winner {
        Some(id) => format!(
            "**Ruleta terminada!** ({} participantes). El ganador es... **<@{}>**",
            ls_final.len(),
            id
        ),
        None => "**Ruleta terminada!** No se metió nadie, todos son unas putas...".to_string(),
    };

    reply
        .edit(ctx, 
            poise::CreateReply::default()
                .content(msg_final)
                .components(vec![]))
        .await?;
    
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
