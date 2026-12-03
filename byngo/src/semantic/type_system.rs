use std::fmt;

/// Types supported by Byngo's initial type system.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Type {
    Integer,
    Float,
    String,
    Boolean,
    Unit,

    /// A type that has not yet been inferred.
    Unknown,
}

impl Type {
    /// Returns true when this type represents an integer.
    pub fn is_integer(&self) -> bool {
        matches!(self, Type::Integer)
    }

    /// Returns true when this type represents a floating-point number.
    pub fn is_float(&self) -> bool {
        matches!(self, Type::Float)
    }

    /// Returns true when this type represents a string.
    pub fn is_string(&self) -> bool {
        matches!(self, Type::String)
    }

    /// Returns true when this type represents a boolean.
    pub fn is_boolean(&self) -> bool {
        matches!(self, Type::Boolean)
    }

    /// Returns true when this type represents an unresolved type.
    pub fn is_unknown(&self) -> bool {
        matches!(self, Type::Unknown)
    }

    /// Attempts to unify two types.
    ///
    /// Unknown can be resolved to a known type.
    /// Two different known types cannot be unified.
    pub fn unify(left: &Type, right: &Type) -> Option<Type> {
        match (left, right) {
            (Type::Unknown, other) => Some(other.clone()),
            (other, Type::Unknown) => Some(other.clone()),

            (Type::Integer, Type::Integer) => Some(Type::Integer),
            (Type::Float, Type::Float) => Some(Type::Float),
            (Type::String, Type::String) => Some(Type::String),
            (Type::Boolean, Type::Boolean) => Some(Type::Boolean),
            (Type::Unit, Type::Unit) => Some(Type::Unit),

            _ => None,
        }
    }

    /// Checks whether a value of `actual` type can be assigned
    /// to a variable of `expected` type.
    pub fn accepts(expected: &Type, actual: &Type) -> bool {
        Self::unify(expected, actual).is_some()
    }
}

impl fmt::Display for Type {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let name = match self {
            Type::Integer => "Integer",
            Type::Float => "Float",
            Type::String => "String",
            Type::Boolean => "Boolean",
            Type::Unit => "Unit",
            Type::Unknown => "Unknown",
        };

        write!(f, "{}", name)
    }
}

#[cfg(test)]
mod tests {
    use super::Type;

    #[test]
    fn identical_types_unify() {
        assert_eq!(
            Type::unify(&Type::Integer, &Type::Integer),
            Some(Type::Integer)
        );
    }

    #[test]
    fn float_types_unify_only_with_float_types() {
        assert_eq!(Type::unify(&Type::Float, &Type::Float), Some(Type::Float));
        assert_eq!(Type::unify(&Type::Float, &Type::Integer), None);
    }

    #[test]
    fn unknown_resolves_to_known_type() {
        assert_eq!(
            Type::unify(&Type::Unknown, &Type::String),
            Some(Type::String)
        );
    }

    #[test]
    fn incompatible_types_do_not_unify() {
        assert_eq!(Type::unify(&Type::Integer, &Type::String), None);
    }

    #[test]
    fn assignment_checks_type_compatibility() {
        assert!(Type::accepts(&Type::Integer, &Type::Integer));
        assert!(!Type::accepts(&Type::Integer, &Type::Boolean));
    }

    #[test]
    fn types_have_readable_names() {
        assert_eq!(Type::Integer.to_string(), "Integer");
        assert_eq!(Type::Float.to_string(), "Float");
        assert_eq!(Type::Boolean.to_string(), "Boolean");
    }
}
