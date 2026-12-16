use crate::Project;
use crate::RuleDoc;
use crate::RuleRelation;
use crate::RuleViolation;

pub trait Rule {
    fn name(&self) -> &'static str;
    fn code(&self) -> &'static str;
    fn doc(&self) -> RuleDoc;
    fn check(&self, project: &Project) -> Vec<RuleViolation>;
    fn requires(&self) -> &'static [&'static str] {
        &[]
    }
    fn relations(&self) -> &'static [RuleRelation] {
        &[]
    }
    fn namespace(&self) -> &'static str {
        "local"
    }
}

// no test_usage necessary
