use super::resolver::Resolver;

pub fn install_prelude(resolver: &mut Resolver) -> Result<(), String> {
    resolver.define_builtin("print")?;
    resolver.define_builtin("println")?;
    resolver.define_builtin("input")?;
    resolver.define_builtin("panic")?;
    resolver.define_builtin("len")?;
    resolver.define_builtin("typeof")?;
    resolver.define_builtin("to_float")?;
    resolver.define_builtin("to_integer")?;

    Ok(())
}
