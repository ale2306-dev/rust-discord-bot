use poise::serenity_prelude as serenity;
use std::env;
mod commands;
mod data;


#[tokio::main]
async fn main() {
    //Obtener token del .env
    dotenvy::dotenv().ok();
    let token = match env::var("DISCORD_TOKEN") {
        Ok(res) => {
            println!("Token encontrado!");
            res
        }
        Err(err) => panic!("Ha ocurrido un error: {}", err),
    };

    //Framework

    let framework = poise::Framework::builder()
        .options(poise::FrameworkOptions {
            commands: vec![commands::ping(), commands::dado(), commands::coñete(),commands::insultar(), commands::ruleta()],
            ..Default::default()})
        .setup(|ctx, ready, framework| {
            Box::pin(async move {
                // let guild_id = serenity::GuildId::new(1556444191272214570);
                poise::builtins::register_globally(ctx, &framework.options().commands).await?;
                println!("Bot conectado: {}", ready.user.name);
                Ok(commands::Data {})
            })
        })
        .build();
    
    //Levantar Conexión

    let intents = serenity::GatewayIntents::non_privileged();

    let mut client = match serenity::Client::builder(token, intents).framework(framework).await {
        Ok(cliente) => {
            println!("Cliente levantado!");
            cliente
        }
        Err(err) => panic!("Error al levantar el cliente: {}", err),
    };
    
    match client.start().await {
        Ok(()) => (),
        Err(err) => panic!("Error en ejecución: {}", err),
    }
}
