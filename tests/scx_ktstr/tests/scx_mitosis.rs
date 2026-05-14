use ktstr::declare_scheduler;
use ktstr::prelude::*;

declare_scheduler!(MITOSIS, {
    name = "mitosis",
    binary = "scx_mitosis",
    topology = (1, 2, 4, 1),
    sched_args = [],
});

#[ktstr_test(scheduler = MITOSIS, duration_s = 12, watchdog_s = 5, no_perf_mode,
             llcs = 1, cores = 2, threads = 1)]
fn two_cgroups(ctx: &Ctx) -> Result<AssertResult> {
    execute_defs(
        ctx,
        vec![
            CgroupDef::named("cg_0").workers(2),
            CgroupDef::named("cg_1").workers(2),
        ],
    )
}

#[ktstr_test(scheduler = MITOSIS, duration_s = 12, watchdog_s = 5, no_perf_mode,
             llcs = 2, cores = 2, threads = 2)]
fn single_cgroup_many_workers(ctx: &Ctx) -> Result<AssertResult> {
    execute_defs(ctx, vec![CgroupDef::named("cg_0").workers(8)])
}

#[ktstr_test(scheduler = MITOSIS, duration_s = 12, watchdog_s = 5, no_perf_mode,
             llcs = 2, cores = 2, threads = 1)]
fn four_cgroups(ctx: &Ctx) -> Result<AssertResult> {
    execute_defs(
        ctx,
        vec![
            CgroupDef::named("cg_0").workers(2),
            CgroupDef::named("cg_1").workers(2),
            CgroupDef::named("cg_2").workers(2),
            CgroupDef::named("cg_3").workers(2),
        ],
    )
}

#[ktstr_test(scheduler = MITOSIS, duration_s = 12, watchdog_s = 5, no_perf_mode,
             numa_nodes = 2, llcs = 2, cores = 2, threads = 1)]
fn asymmetric_load(ctx: &Ctx) -> Result<AssertResult> {
    execute_defs(
        ctx,
        vec![
            CgroupDef::named("cg_heavy").workers(6),
            CgroupDef::named("cg_light").workers(1),
        ],
    )
}

#[ktstr_test(scheduler = MITOSIS, duration_s = 12, watchdog_s = 5, no_perf_mode,
             llcs = 1, cores = 4, threads = 1)]
fn cpuset_split(ctx: &Ctx) -> Result<AssertResult> {
    let steps = vec![Step::with_defs(
        vec![
            CgroupDef::named("cg_0").with_cpuset(CpusetSpec::Disjoint { index: 0, of: 2 }),
            CgroupDef::named("cg_1").with_cpuset(CpusetSpec::Disjoint { index: 1, of: 2 }),
        ],
        HoldSpec::FULL,
    )];
    execute_steps(ctx, steps)
}

#[ktstr_test(scheduler = MITOSIS, duration_s = 12, watchdog_s = 5, no_perf_mode,
             extra_sched_args = ["--enable-llc-awareness"],
             llcs = 2, cores = 4, threads = 1)]
fn llc_aware(ctx: &Ctx) -> Result<AssertResult> {
    execute_defs(
        ctx,
        vec![
            CgroupDef::named("cg_0").workers(4),
            CgroupDef::named("cg_1").workers(4),
        ],
    )
}

#[ktstr_test(scheduler = MITOSIS, duration_s = 12, watchdog_s = 5, no_perf_mode,
             extra_sched_args = ["--enable-llc-awareness", "--enable-work-stealing"],
             llcs = 2, cores = 4, threads = 1)]
fn llc_work_stealing(ctx: &Ctx) -> Result<AssertResult> {
    execute_defs(
        ctx,
        vec![
            CgroupDef::named("cg_0").workers(4),
            CgroupDef::named("cg_1").workers(4),
        ],
    )
}

#[ktstr_test(scheduler = MITOSIS, duration_s = 12, watchdog_s = 5, no_perf_mode,
             extra_sched_args = ["--enable-borrowing"],
             llcs = 1, cores = 4, threads = 2)]
fn cpu_borrowing(ctx: &Ctx) -> Result<AssertResult> {
    execute_defs(
        ctx,
        vec![
            CgroupDef::named("cg_0").workers(4),
            CgroupDef::named("cg_1").workers(4),
        ],
    )
}
