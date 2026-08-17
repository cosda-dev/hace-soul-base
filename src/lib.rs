//! hace-soul-base â€” Authority + Identity kernel (Aura component)
//! canon: SMF://hace.agem.executor-mesh.v1 (soul=aura component)
//!
//! SoulKernel = universal authority interface for all Allia types.
//! Aura = authority/governance name in AGEM.
//!   Coda-Aura: global authority validation (trust, policy, ZES)
//!   Hyda-Aura: local RC enforcement + safety boundary
//!
//! Authority levels: L1 Auto | L2 Assist | L3 Locked (Alliah only)
//! Every Allia must pass SoulKernel before execution (no bypass).

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use thiserror::Error;
use blake3::Hasher;

// â”€â”€ Authority context (input to SoulKernel) â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthCtx {
    pub actor_id:    String,
    pub agent_id:    String,
    pub action:      String,
    pub auth_level:  u8,    // 1=Auto, 2=Assist, 3=Locked
    pub zes_sig:     Option<String>,
    pub hi_approved: bool,
}

impl AuthCtx {
    pub fn auto(actor: &str, agent: &str, action: &str) -> Self {
        Self { actor_id:actor.into(), agent_id:agent.into(), action:action.into(),
               auth_level:1, zes_sig:None, hi_approved:false }
    }
    pub fn with_zes(mut self, sig: &str) -> Self { self.zes_sig = Some(sig.into()); self }
    pub fn with_hi(mut self) -> Self { self.hi_approved = true; self }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthResult {
    pub allowed:     bool,
    pub reason:      String,
    pub trust_score: u32,   // 0-100
    pub atrust_log:  Option<String>, // log ID for Atrust ledger
}

impl AuthResult {
    pub fn allow(trust: u32) -> Self {
        Self { allowed:true, reason:"ok".into(), trust_score:trust, atrust_log:None }
    }
    pub fn deny(reason: &str) -> Self {
        Self { allowed:false, reason:reason.into(), trust_score:0, atrust_log:None }
    }
}

#[derive(Debug, Error)]
pub enum SoulError {
    #[error("ZES signature invalid")]
    ZesInvalid,
    #[error("authority denied: {reason}")]
    AuthDenied { reason: String },
    #[error("HI approval required for {action}")]
    HiRequired { action: String },
    #[error("identity not found: {aid}")]
    IdentityNotFound { aid: String },
}

// â”€â”€ SoulKernel trait â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€

#[async_trait]
pub trait SoulKernel: Send + Sync {
    fn kernel_id(&self) -> &str;

    /// Verify ZES signature (Ed25519 in production; hash-check in devnet)
    async fn verify_zes(&self, ctx: &AuthCtx) -> bool;

    /// Validate authority level for action
    async fn authorize(&self, ctx: AuthCtx) -> Result<AuthResult, SoulError>;

    /// Enforce RC constraints (post-execution audit)
    async fn enforce_rc(&self, agent_id: &str, action: &str, result: &serde_json::Value)
        -> Result<(), SoulError>;
}

// â”€â”€ DevnetSoul â€” mock authority for devnet â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€

pub struct DevnetSoul {
    pub id:    String,
    strict:    bool,  // false = always pass ZES (devnet mode)
}

impl DevnetSoul {
    pub fn new(id: &str, strict: bool) -> Self {
        Self { id: id.to_string(), strict }
    }
    pub fn devnet(id: &str) -> Self { Self::new(id, false) }
}

#[async_trait]
impl SoulKernel for DevnetSoul {
    fn kernel_id(&self) -> &str { &self.id }

    async fn verify_zes(&self, ctx: &AuthCtx) -> bool {
        if !self.strict { return true; }
        ctx.zes_sig.as_deref().map(|s| s.len() >= 64).unwrap_or(false)
    }

    async fn authorize(&self, ctx: AuthCtx) -> Result<AuthResult, SoulError> {
        if !self.verify_zes(&ctx).await {
            return Err(SoulError::ZesInvalid);
        }
        if ctx.auth_level >= 3 && !ctx.hi_approved {
            return Err(SoulError::HiRequired { action: ctx.action });
        }
        Ok(AuthResult::allow(75))
    }

    async fn enforce_rc(&self, _agent: &str, _action: &str, _result: &serde_json::Value)
        -> Result<(), SoulError> { Ok(()) }
}

// â”€â”€ IdentityRecord â€” AID binding â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IdentityRecord {
    pub aid:           String,
    pub projection:    String,  // "alliag" | "alliah" | "alliar" | "alliam" | "alliav"
    pub owner_aid:     String,
    pub trust_score:   u32,
    pub active:        bool,
    pub soul_bound:    bool,    // true = Alliah with HIE soul
    pub fingerprint:   String,  // blake3 hash of identity data
}

impl IdentityRecord {
    pub fn new(aid: &str, projection: &str, owner: &str) -> Self {
        let mut h = Hasher::new();
        h.update(aid.as_bytes()); h.update(projection.as_bytes()); h.update(owner.as_bytes());
        Self {
            aid:          aid.to_string(),
            projection:   projection.to_string(),
            owner_aid:    owner.to_string(),
            trust_score:  70,
            active:       true,
            soul_bound:   projection == "alliah",
            fingerprint:  format!("{}", h.finalize().to_hex()),
        }
    }
}

// â”€â”€ RC Policy (3-level authority model) â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RcPolicy {
    pub l1_actions: Vec<String>,  // Auto â€” no confirmation
    pub l2_actions: Vec<String>,  // Assist â€” propose + timeout confirm
    pub l3_actions: Vec<String>,  // Locked â€” mandatory HI real-time
}

impl RcPolicy {
    pub fn default_alliag() -> Self {
        Self {
            l1_actions: vec!["compute".into(), "monitor".into(), "report".into(),
                             "optimize".into(), "route".into()],
            l2_actions: vec!["schedule".into(), "notify".into(), "fetch".into()],
            l3_actions: vec![],  // Alliag cannot do L3
        }
    }
    pub fn default_alliah() -> Self {
        Self {
            l1_actions: vec!["compute".into(), "monitor".into(), "optimize".into()],
            l2_actions: vec!["schedule".into(), "advise".into(), "draft".into()],
            l3_actions: vec!["transfer".into(), "delete".into(), "revoke".into(),
                             "sign_contract".into(), "authorize_payment".into()],
        }
    }
    pub fn level_for(&self, action: &str) -> u8 {
        if self.l1_actions.iter().any(|a| action.starts_with(a.as_str())) { return 1; }
        if self.l2_actions.iter().any(|a| action.starts_with(a.as_str())) { return 2; }
        if self.l3_actions.iter().any(|a| action.starts_with(a.as_str())) { return 3; }
        1 // default L1
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn devnet_soul_allows_auto() {
        let soul = DevnetSoul::devnet("ds-001");
        let ctx  = AuthCtx::auto("aid://u1", "ag-001", "compute");
        let r    = soul.authorize(ctx).await.unwrap();
        assert!(r.allowed);
        assert_eq!(r.trust_score, 75);
    }

    #[tokio::test]
    async fn devnet_soul_l3_needs_hi() {
        let soul = DevnetSoul::devnet("ds-001");
        let mut ctx = AuthCtx::auto("aid://u1", "ah-001", "transfer");
        ctx.auth_level = 3;
        let err = soul.authorize(ctx).await;
        assert!(matches!(err, Err(SoulError::HiRequired { .. })));
    }

    #[tokio::test]
    async fn devnet_soul_l3_with_hi_ok() {
        let soul = DevnetSoul::devnet("ds-001");
        let ctx = AuthCtx::auto("aid://u1", "ah-001", "transfer")
            .with_hi();
        let r = soul.authorize(AuthCtx { auth_level:3, ..ctx }).await.unwrap();
        assert!(r.allowed);
    }

    #[test]
    fn rc_policy_level_routing() {
        let p = RcPolicy::default_alliah();
        assert_eq!(p.level_for("compute"),           1);
        assert_eq!(p.level_for("schedule_meeting"),  2);
        assert_eq!(p.level_for("transfer_asset"),    3);
    }

    #[test]
    fn identity_record_fingerprint() {
        let r1 = IdentityRecord::new("aid://a1", "alliag", "aid://owner");
        let r2 = IdentityRecord::new("aid://a2", "alliah", "aid://owner");
        assert_ne!(r1.fingerprint, r2.fingerprint);
        assert!(r2.soul_bound);
        assert!(!r1.soul_bound);
    }
}
