use crate::site::Site;
use a2a::{
    AgentCapabilities, AgentCard, AgentInterface, AgentProvider, AgentSkill,
    HttpAuthSecurityScheme, SecurityScheme, TRANSPORT_PROTOCOL_JSONRPC,
};
use std::collections::HashMap;

pub const MODES: [&str; 2] = ["text/plain", "application/json"];

pub fn card(site: &Site) -> AgentCard {
    let modes: Vec<String> = MODES.iter().map(|m| m.to_string()).collect();
    AgentCard {
        name: site.name.into(),
        description: site.description.into(),
        version: site.version.into(),
        supported_interfaces: vec![AgentInterface {
            url: site.endpoint(),
            protocol_binding: TRANSPORT_PROTOCOL_JSONRPC.into(),
            protocol_version: a2a::VERSION.into(),
            tenant: None,
        }],
        capabilities: AgentCapabilities {
            streaming: Some(false),
            push_notifications: Some(false),
            extensions: None,
            extended_agent_card: Some(false),
        },
        default_input_modes: modes.clone(),
        default_output_modes: modes,
        skills: site
            .skills
            .iter()
            .map(|s| AgentSkill {
                id: s.id.into(),
                name: s.name.into(),
                description: describe(s),
                tags: s.tags.iter().map(|t| t.to_string()).collect(),
                examples: Some(s.examples.iter().map(|e| e.to_string()).collect()),
                input_modes: None,
                output_modes: None,
                security_requirements: None,
            })
            .collect(),
        provider: Some(AgentProvider {
            organization: site.provider.into(),
            url: site.provider_url.into(),
        }),
        documentation_url: Some(site.docs.into()),
        icon_url: Some(site.icon.into()),
        security_schemes: Some(HashMap::from([(
            "savedTasks".to_string(),
            SecurityScheme::HttpAuth(HttpAuthSecurityScheme {
                scheme: "Bearer".into(),
                description: Some(format!(
                    "Optional. Only needed to save tasks and read, list or cancel them later. Sign-up steps: {}/auth.md",
                    site.origin
                )),
                bearer_format: None,
            }),
        )])),
        security_requirements: None,
        signatures: None,
    }
}

fn describe(skill: &crate::site::Skill) -> String {
    if skill.params.is_empty() {
        return skill.description.into();
    }
    let params: Vec<String> = skill
        .params
        .iter()
        .map(|p| {
            format!(
                "{} ({}{})",
                p.name,
                if p.required { "required, " } else { "" },
                p.about
            )
        })
        .collect();
    format!("{} Arguments: {}.", skill.description, params.join("; "))
}

pub fn json(site: &Site) -> String {
    serde_json::to_string(&card(site)).expect("the card is plain data")
}
