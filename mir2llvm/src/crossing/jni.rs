//! JNI calls the same MIR operations as other native clients, without an intermediate exported
//! function or platform aggregate ABI. A JVM long carries a number or an address. The generated
//! caller keeps its direct buffer and any lenders alive until the native call returns.

use super::*;
use rattle_lower::mono::MonoFuncId;

impl<'t> Emitter<'t> {
    pub(super) fn jni_import(
        &self,
        mut code: Code<'t>,
        path: &str,
        symbol: &str,
        parameters: &[Id],
        result: Id,
    ) -> Result<Code<'t>> {
        if path != "jni_raw::address"
            || symbol != "GetDirectBufferAddress"
            || parameters.len() != 2
            || parameters
                .iter()
                .chain([&result])
                .any(|&id| *self.types.get(id) != Type::RawPointer)
        {
            return Err(format!("unsupported JNI import {path} as {symbol}"));
        }
        // JNI specification, NIO Support, GetDirectBufferAddress, linkage index 230.
        let functions = code.value(format_args!("load ptr, ptr %a0, align 8"));
        let slot = code.value(format_args!("getelementptr ptr, ptr {functions}, i64 230"));
        let address = code.value(format_args!("load ptr, ptr {slot}, align 8"));
        let answer = code.value(format_args!(
            "call ptr {address}(ptr %a0, ptr %a1) nounwind"
        ));
        code.line(format_args!("ret ptr {answer}"));
        Ok(code)
    }

    pub(super) fn jni_export(
        &mut self,
        symbol: &str,
        id: MonoFuncId,
        source: &Signature,
        parameters: &[Id],
        result: Id,
    ) -> Result<String> {
        if !symbol.starts_with("Java_") {
            return Err(format!("invalid JNI entry name {symbol}"));
        }
        let name = self.function(id);
        let mut code = self.code(symbol, symbol, None);
        if symbol.ends_with("_Native_contract") {
            if !parameters.is_empty()
                || !source.parameters.is_empty()
                || source.receiver.is_some()
                || !matches!(self.types.get(result), Type::Int(i) if i.bits() == 64)
            {
                return Err("JNI contract requires a nullary 64-bit integer function".into());
            }
            let value = code.value(format_args!("call fastcc i64 {name}()"));
            code.line(format_args!("ret i64 {value}"));
            return Ok(self.defined(
                &format!("\ndefine i64 @{symbol}(ptr %env, ptr %class) #0"),
                code,
            ));
        }
        if symbol.ends_with("_address") {
            if parameters.len() != 2
                || parameters
                    .iter()
                    .chain([&result])
                    .any(|&id| *self.types.get(id) != Type::RawPointer)
            {
                return Err("JNI address needs two raw pointers and a pointer result".into());
            }
            let ptr = code.value(format_args!(
                "call fastcc ptr {name}(ptr %env, ptr %buffer)"
            ));
            let address = code.value(format_args!("ptrtoint ptr {ptr} to i64"));
            code.line(format_args!("ret i64 {address}"));
            return Ok(self.defined(
                &format!("\ndefine i64 @{symbol}(ptr %env, ptr %class, ptr %buffer) #0"),
                code,
            ));
        }
        let signature = self.signature(parameters, result)?;
        let returned = code.value(format_args!("inttoptr i64 %out to ptr"));
        let mut arguments = Vec::new();
        if signature.is_result_in_memory {
            arguments.push(format!("ptr {returned}"));
        }
        let mut own = vec![
            "ptr %env".to_owned(),
            "ptr %class".into(),
            "i64 %out".into(),
        ];
        if parameters.len() != source.parameters.len() || source.receiver.is_some() {
            return Err("JNI requires a free function matching its interface".into());
        }
        let mut has_lent = false;
        let mut rooms = Vec::new();
        for (&ty, arg) in parameters.iter().zip(&source.parameters) {
            let mut next = || {
                let var = format!("%p{}", own.len());
                own.push(format!("i64 {var}"));
                var
            };
            let raw = next();
            let lent = self.lent(&arg.ty)?;
            has_lent |= lent.is_some();
            if lent.is_none() {
                self.check_address(ty, &arg.ty, false)?;
            }
            if self.slice_of(ty).is_some() {
                let len = next();
                let at = code.value(format_args!("inttoptr i64 {raw} to ptr"));
                arguments.extend([format!("ptr {at}"), format!("i64 {len}")]);
                continue;
            }
            if matches!(
                self.types.get(ty),
                Type::Int(_) | Type::Bool | Type::Usize | Type::Isize
            ) {
                let width = self.options.target.width();
                let scalar = Scalar::of(self.types, ty, width).ok_or("JNI needs an integer")?;
                let text = scalar.text();
                let it = match scalar.bytes(width) {
                    1 | 2 | 4 => code.value(format_args!("trunc i64 {raw} to {text}")),
                    8 => raw,
                    _ => return Err(self.no_type(ty, "JNI has at most 64 bits")),
                };
                arguments.push(format!("{text} {it}"));
                continue;
            }
            let at = code.value(format_args!("inttoptr i64 {raw} to ptr"));
            if self.is_room_for_borrow(&arg.ty) {
                rooms.push(at.clone());
            }
            if lent.is_some()
                || matches!(arg.ty, interface::Type::Reference { .. })
                || option_of(&arg.ty)
                    .is_some_and(|it| matches!(it, interface::Type::Reference { .. }))
            {
                arguments.push(format!("ptr {at}"));
            } else {
                self.check_c(ty, false)?;
                self.check_variants(&mut code, ty, &at)?;
                let form = self.form(ty)?;
                arguments.extend(value::passed(&mut code, &form, &at));
            }
        }
        self.check_crossing_result(source, result, has_lent)?;
        if *self.types.get(result) != Type::Unit {
            self.check_c(result, false)?;
        }
        let call = format!(
            "call fastcc {} {name}({})",
            signature.result,
            arguments.join(", ")
        );
        if signature.result == "void" {
            code.line(format_args!("{call}"));
        } else {
            let value = code.value(format_args!("{call}"));
            let form = self.form(result)?;
            let count = form.registers().map_or(0, |it| it.len());
            let registers = value::split(&mut code, &signature.result, count, value);
            value::put(&mut code, &form, &registers, &returned);
        }
        for it in rooms {
            clears_none_at(&mut code, &it);
        }
        if self.is_borrow(result)? {
            clears_none(&mut code, &returned);
        }
        code.line(format_args!("ret void"));
        Ok(self.defined(
            &format!("\ndefine void @{symbol}({}) #0", own.join(", ")),
            code,
        ))
    }
}
