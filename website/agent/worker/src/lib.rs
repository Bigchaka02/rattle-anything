mod plan;
pub mod profile;

#[cfg(target_arch = "wasm32")]
mod entry {
    use worker::*;

    #[event(fetch)]
    async fn fetch(req: Request, env: Env, _ctx: Context) -> Result<Response> {
        site_agent::cloudflare::serve(&super::profile::SITE, req, env).await
    }

    #[event(scheduled)]
    async fn scheduled(_event: ScheduledEvent, env: Env, _ctx: ScheduleContext) {
        site_agent::cloudflare::clean(env).await
    }
}
