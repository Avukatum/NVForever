use fnv_script::ir::{RefIndex, VarRef, XCall};
use fnv_script::vm::{ArgValue, Host, RunOpts, Value, Vm, VmError, XVal};
use fnv_script::FunctionTable;

#[derive(Default)]
struct HostState {
    refs: Vec<u32>,
    loaded: bool,
    value: Value,
    calls: Vec<(Option<Value>, Vec<XVal>)>,
    no_ref_calls: Vec<String>,
    fail_ext: bool,
    skips: Vec<String>,
}

impl Host for HostState {
    fn get_var(&mut self, _: &VarRef) -> Result<Value, String> {
        Ok(self.value)
    }

    fn set_var(&mut self, _: &VarRef, value: Value) -> Result<(), String> {
        self.value = value;
        Ok(())
    }

    fn ref_value(&mut self, reference: RefIndex) -> Result<Value, String> {
        self.refs.get(usize::from(reference.0) - 1).copied().map(Value::Ref).ok_or_else(|| "missing reference".into())
    }

    fn call(&mut self, _: u16, _: Option<Value>, _: &[ArgValue]) -> Result<Value, String> {
        panic!("the classic extender call must use its named handler")
    }

    fn game_loaded(&mut self, restarted: bool) -> bool {
        assert!(!restarted);
        !std::mem::replace(&mut self.loaded, true)
    }

    fn ext_call(&mut self, name: &str, on: Option<Value>, args: &[XVal]) -> Option<Result<XVal, String>> {
        assert_eq!(name, "editoridtoformid");
        if self.fail_ext {
            return Some(Err("extender host failure".into()));
        }
        self.calls.push((on, args.to_vec()));
        Some(Ok(XVal::Ref(0x1234)))
    }

    fn no_reference_call(&mut self, name: &str, _on: Option<Value>, _call: &XCall) {
        self.no_ref_calls.push(name.to_string());
    }

    fn skipped(&mut self, error: &VmError) {
        self.skips.push(error.to_string());
    }
}

fn table() -> FunctionTable {
    FunctionTable::load(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../schemas/script/functions.json")).unwrap()
}

fn run_with(table: &FunctionTable, host: &mut HostState, bytes: &[u8], strict: bool) -> Result<(), VmError> {
    let decoded = fnv_script::decode(bytes, table);
    let mut vm = Vm::new(table, host, RunOpts { strict, ..RunOpts::default() });
    vm.run(&decoded.program.top).map(|_| ())
}

fn run(table: &FunctionTable, host: &mut HostState, bytes: &[u8]) -> Result<(), VmError> {
    run_with(table, host, bytes, true)
}

#[test]
fn classic_extender_values_reach_the_existing_load_and_editor_id_handlers() {
    let table = table();
    let mut host = HostState::default();
    // Two Set statements containing classic GetGameLoaded and EditorIDToFormID expressions.
    let loaded = b"\x15\0\x0b\0s\x01\0\x06\0 X\xac\x14\0\0";
    run(&table, &mut host, loaded).unwrap();
    assert_eq!(host.value, Value::Num(1.0));
    run(&table, &mut host, loaded).unwrap();
    assert_eq!(host.value, Value::Num(0.0));

    let editor_id = b"\x15\0\x18\0f\x01\0\x13\0 X\x28\x31\x0d\0\x01\0\x09\0TestLight";
    run(&table, &mut host, editor_id).unwrap();
    assert_eq!(host.value, Value::Ref(0x1234));
    assert_eq!(host.calls, [(None, vec![XVal::Str("TestLight".into())])]);
}

#[test]
fn classic_extender_parameters_and_receivers_keep_the_vm_admission_rules() {
    let table = table();
    let mut host = HostState::default();
    let malformed = b"\x28\x31\x05\0\x01\0\x09\0A";
    assert!(matches!(run(&table, &mut host, malformed), Err(VmError::Raw("parameter"))));

    let on = b"\x1c\0\x01\0\x28\x31\x0d\0\x01\0\x09\0TestLight";
    assert!(matches!(run(&table, &mut host, on), Err(VmError::Host(_))));
    host.refs.push(0);
    run(&table, &mut host, on).unwrap();
    assert!(host.calls.is_empty());
    assert_eq!(host.no_ref_calls, ["editoridtoformid"]);

    host.refs[0] = 0x14;
    run(&table, &mut host, on).unwrap();
    assert_eq!(host.calls, [(Some(Value::Ref(0x14)), vec![XVal::Str("TestLight".into())])]);
}

#[test]
fn classic_extender_errors_recover_in_lenient_mode_and_propagate_in_strict_mode() {
    let table = table();
    // Standalone EditorIDToFormID call followed by `Set var to GetGameLoaded`.
    let script = b"\x28\x31\x0d\0\x01\0\x09\0TestLight\x15\0\x0b\0s\x01\0\x06\0 X\xac\x14\0\0";

    let mut strict_host = HostState { fail_ext: true, ..Default::default() };
    assert!(matches!(run_with(&table, &mut strict_host, script, true), Err(VmError::Host(_))));
    assert!(!strict_host.loaded);
    assert!(strict_host.skips.is_empty());

    let mut lenient_host = HostState { fail_ext: true, ..Default::default() };
    run_with(&table, &mut lenient_host, script, false).unwrap();
    assert_eq!(lenient_host.skips.len(), 1);
    assert!(lenient_host.loaded);
    assert_eq!(lenient_host.value, Value::Num(1.0));
}
