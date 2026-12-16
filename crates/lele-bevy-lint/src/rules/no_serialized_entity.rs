use atomic_delegate_macros::atomic_delegate;
use atomic_delegate_macros::atomic_delegates;
use lele_lint::Category;
use lele_lint::ExampleFile;
use lele_lint::Project;
use lele_lint::RuleDoc;
use lele_lint::RuleViolation;
use lele_lint::traits::Rule;
use rule_examples_macro::lele_rule;

pub struct NoSerializedEntity;

#[lele_rule(
    code = "LELEBEVY009",
    name = "no_serialized_entity",
    category = Types,
    summary = "A struct or enum that derives `Serialize` or `Deserialize` must not contain `Entity` in any field type, including nested generics (`Vec<Entity>`, `Option<Entity>`, tuples, arrays).",
    why = "An `Entity` id is only meaningful inside one running `World`; serialized it becomes a dangling number on load or on another peer.",
    fix = "Send the stable domain id instead (e.g. a `PeerId` / `RoomName`) and map it to an `Entity` at runtime.",
    namespace = "bevy",
)]
#[rustfmt::skip]
impl Rule for NoSerializedEntity {
    #[atomic_delegate(NoSerializedEntity, Rule)]
    fn check(&self, project: &Project) -> Vec<RuleViolation> {}
}

impl NoSerializedEntity {
    pub(crate) fn struct_has_entity(struct_def: &syn::ItemStruct) -> bool {
        match &struct_def.fields {
            syn::Fields::Named(fields) => fields
                .named
                .iter()
                .any(|field| Self::contains_entity(&field.ty)),
            syn::Fields::Unnamed(fields) => fields
                .unnamed
                .iter()
                .any(|field| Self::contains_entity(&field.ty)),
            syn::Fields::Unit => false,
        }
    }
}

#[atomic_delegates]
impl NoSerializedEntity {
    pub(crate) fn is_serialized(attrs: &[syn::Attribute]) -> bool {}
    pub(crate) fn contains_entity(ty: &syn::Type) -> bool {}
    pub(crate) fn enum_has_entity(item_enum: &syn::ItemEnum) -> bool {}
}

// no test_usage necessary
