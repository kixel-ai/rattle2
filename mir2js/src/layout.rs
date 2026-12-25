//! Where a value has a `Vec` in memory, for the runtime to find what a borrow leads to.

use crate::emit::Emitter;
use rattle_ir::interface::VEC;
use rattle_ir::types::{Id, Result, Type};
use std::fmt::Write;

/// The types whose layouts a module's shells name.
#[derive(Default)]
pub struct Layouts(Vec<Id>);

impl Layouts {
    /// The constant that has a type's layout. No name of Rattle's has a `$`.
    pub fn name(&mut self, of: Id) -> String {
        let at = self.0.iter().position(|it| *it == of);
        let at = at.unwrap_or_else(|| {
            self.0.push(of);
            self.0.len() - 1
        });
        format!("$layout{at}")
    }

    /// The constants, also those that only the others name.
    pub fn write(mut self, emitter: &mut Emitter) -> Result<String> {
        let mut text = String::new();
        let mut at = 0;
        while let Some(&of) = self.0.get(at) {
            let slots = emitter.form(of)?.slots;
            let owned = self.owned(emitter, of, 0, &[])?;
            // A type can have a `Vec` of itself, so only a call gets to the others.
            let owned = match owned.is_empty() {
                true => String::new(),
                false => format!(", owned: () => [{}]", owned.join(", ")),
            };
            let _ = writeln!(
                text,
                "const $layout{at}: rs.Layout = {{ slots: {slots}{owned} }};"
            );
            at += 1;
        }
        Ok(text)
    }

    /// Each `Vec` in a value from this slot on, and each array that has some. It is there if the slots in `when` are the numbers
    /// of those variants. What another pointer leads to, such as that of a `Box` or a map, isn't among them.
    fn owned(
        &mut self,
        emitter: &mut Emitter,
        of: Id,
        slot: u64,
        when: &[(u64, usize)],
    ) -> Result<Vec<String>> {
        let tests = || {
            let tests = when
                .iter()
                .map(|(slot, variant)| format!("[{slot}, {variant}]"));
            tests.collect::<Vec<_>>().join(", ")
        };
        match emitter.types.get(of) {
            Type::Named(path, arguments) if path == VEC => {
                let element = arguments.first().ok_or("a `Vec` of nothing")?;
                let element = self.name(*element);
                return Ok(vec![format!("[{slot}, [{}], {element}]", tests())]);
            }
            Type::Array(element, count) => {
                return Ok(match self.owned(emitter, *element, 0, &[])?.is_empty() {
                    true => Vec::new(),
                    false => {
                        let element = self.name(*element);
                        vec![format!("[{slot}, [{}], {element}, {count}]", tests())]
                    }
                });
            }
            Type::Named(..) => {}
            _ => return Ok(Vec::new()),
        }
        let form = emitter.form(of)?;
        let mut all = Vec::new();
        for (number, fields) in form.fields.iter().enumerate() {
            let mut when = when.to_vec();
            if form.has_tag {
                when.push((slot, number));
            }
            for it in fields {
                all.extend(self.owned(emitter, it.ty, slot + it.slot, &when)?);
            }
        }
        Ok(all)
    }
}
