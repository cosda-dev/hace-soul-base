//! Policy Management for Soul Base Layer
//!
//! This module provides policy DSL evaluation and decision making capabilities.

use crate::identity::ActorId;
use serde::{Deserialize, Serialize};

/// Represents a policy that can be evaluated
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Policy {
    pub id: String,
    pub rules: Vec<PolicyRule>,
}

/// A rule within a policy
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PolicyRule {
    pub resource: String,
    pub action: String,
    pub effect: PolicyEffect,
    pub condition: String, // Simplified as string for now
}

/// The effect of a policy rule
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PolicyEffect {
    Allow,
    Deny,
}

/// Result of a policy evaluation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PolicyResult {
    pub effect: PolicyEffect,
    pub matched_rule: Option<PolicyRule>,
}

/// Context for policy evaluation
#[derive(Debug, Clone)]
pub struct PolicyContext {
    pub actor_id: ActorId,
    pub action: String,
    pub resource: String,
    pub additional_context: std::collections::HashMap<String, String>,
}

impl PolicyContext {
    /// Creates a new PolicyContext
    pub fn new(actor_id: ActorId, action: String, resource: String) -> Self {
        Self {
            actor_id,
            action,
            resource,
            additional_context: std::collections::HashMap::new(),
        }
    }

    /// Adds additional context to the policy evaluation
    pub fn with_context(mut self, key: String, value: String) -> Self {
        self.additional_context.insert(key, value);
        self
    }
}

/// Evaluates a policy against a given context
pub fn evaluate(policy: &Policy, context: &PolicyContext) -> anyhow::Result<PolicyResult> {
    // Very simplified policy evaluation
    // In a real implementation, this would parse and evaluate the policy DSL
    
    for rule in &policy.rules {
        // Simple matching logic for demonstration
        if rule.action == context.action && rule.resource == context.resource {
            return Ok(PolicyResult {
                effect: rule.effect,
                matched_rule: Some(rule.clone()),
            });
        }
    }
    
    // Default deny if no rules match
    Ok(PolicyResult {
        effect: PolicyEffect::Deny,
        matched_rule: None,
    })
}