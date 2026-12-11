pub const OPERATIONS: [&str; 2] = ["commit", "hydrate"];
pub const ROUND_STRATEGIES: [&str; 1] = ["NBR5891"];
pub const SYSTEM: &str = "calculo-universal";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rational {
    pub n: i128,
    pub d: i128,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Policy {
    pub seal_policy_id: String,
    pub encoder: String,
    pub round_strategy: String,
    pub context_label: String,
    pub actor_hash: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Expression {
    pub principal: i128,
    pub rate: Rational,
    pub time: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ast {
    pub version: &'static str,
    pub expression: Expression,
    pub policy: Policy,
    pub rounding: Rounding,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rounding {
    pub strategy: String,
    pub places: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Semantic {
    pub id: &'static str,
    pub name: &'static str,
    pub nature: &'static str,
    pub value: &'static str,
    pub lang: &'static str,
    pub status: &'static str,
    pub alternative: &'static str,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Trace {
    pub ast: Ast,
    pub final_result: Rational,
    pub round_strategy: String,
    pub signature: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Projections {
    pub semantic: Semantic,
    pub json: String,
    pub summary: String,
    pub trace: Trace,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProjectionEnvelope {
    pub projections: Projections,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StructuredError {
    pub code: &'static str,
    pub message: &'static str,
    pub reproduce: &'static str,
    pub hint: &'static str,
    pub retryable: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Envelope {
    pub success: bool,
    pub command: &'static str,
    pub data: Option<ProjectionEnvelope>,
    pub error: Option<StructuredError>,
    pub warnings: Vec<String>,
}

pub trait Port {
    fn now(&self) -> &'static str;
    fn new_id(&self) -> &'static str;
    fn emit(&self, event: &str);
}
