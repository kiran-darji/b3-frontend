//! The skills listed on the Experience page, by group. Edit them here.

/// A named group of skills, e.g. "Languages".
pub struct SkillGroup {
    pub name: &'static str,
    pub skills: &'static [&'static str],
}

pub const SKILLS: &[SkillGroup] = &[
    SkillGroup {
        name: "Applied AI",
        skills: &[
            "Multi-agent systems",
            "LangChain",
            "MCP (FastMCP)",
            "AWS Bedrock / AgentCore",
            "LLM evals and benchmarks",
            "Agentic coding (Claude, Copilot)",
            "Autonomous research loops",
        ],
    },
    SkillGroup {
        name: "Languages and libraries",
        skills: &[
            "Python",
            "NumPy",
            "Pandas",
            "Polars",
            "cvxpy",
            "Matplotlib",
            "PyTorch",
            "TensorFlow",
            "SQL",
            "TypeScript / React",
        ],
    },
    SkillGroup {
        name: "Cloud and infrastructure",
        skills: &[
            "AWS",
            "Azure",
            "Terraform",
            "Docker",
            "Kubernetes (k3s)",
            "Linux",
            "Git",
            "CI/CD",
        ],
    },
    SkillGroup {
        name: "Data and monitoring",
        skills: &["InfluxDB", "Telegraf", "MQTT", "Grafana", "Power BI"],
    },
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn groups_are_named_and_not_empty() {
        for group in SKILLS {
            assert!(!group.name.is_empty());
            assert!(!group.skills.is_empty(), "{}", group.name);
        }
    }
}
