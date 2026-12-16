//! Construction of command specifications.

use divan::{AllocProfiler, Bencher};
use mitex_spec::{ArgPattern, ArgShape, CmdShape, CommandSpec};

#[global_allocator]
static ALLOC: AllocProfiler = AllocProfiler::system();

fn main() {
    // Run registered benchmarks.
    divan::main();
}

fn prelude_n(n: i32) -> CommandSpec {
    use mitex_spec::preludes::command::*;
    let mut builder = SpecBuilder::default();
    for i in 0..n {
        builder.add_command(&format!("alpha{i}"), TEX_SYMBOL);
    }
    builder.build()
}

#[divan::bench]
fn prelude_1() {
    prelude_n(1);
}

#[divan::bench]
fn prelude_1000() {
    prelude_n(1000);
}

#[divan::bench]
fn prelude_100000() {
    prelude_n(100000);
}

fn bench_json_deserialize(bencher: Bencher, n: i32) {
    use mitex_spec::query;
    const JSON_TEX_SYMBOL: query::CommandSpecItem = query::CommandSpecItem::Cmd(CmdShape {
        args: ArgShape::Right {
            pattern: ArgPattern::None,
        },
        alias: None,
    });

    let mut spec = query::CommandSpecRepr::default();
    for i in 0..n {
        spec.commands.insert(format!("alpha{i}"), JSON_TEX_SYMBOL);
    }

    let bytes = serde_json::to_vec(&spec).unwrap();
    let bytes = bytes.as_slice();

    bencher.bench(|| {
        let _: query::CommandSpecRepr = serde_json::from_slice(bytes).unwrap();
    });
}

#[divan::bench]
fn deserialize_json_1(bencher: Bencher) {
    bench_json_deserialize(bencher, 1);
}

#[divan::bench]
fn deserialize_json_1000(bencher: Bencher) {
    bench_json_deserialize(bencher, 1000);
}

#[divan::bench]
fn deserialize_json_100000(bencher: Bencher) {
    bench_json_deserialize(bencher, 100000);
}
