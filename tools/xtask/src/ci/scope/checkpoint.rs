use super::*;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct ModuleResult {
    pub module: String,
    pub exit: i32,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Checkpoint {
    pub end: f64,
    pub next: usize,
    pub blocks: usize,
    pub modules: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub active: Option<String>,
    #[serde(default)]
    pub module_next: usize,
    #[serde(default)]
    pub module_results: Vec<ModuleResult>,
    #[serde(default)]
    pub slot_results: Vec<i32>,
}
impl Checkpoint {
    pub fn new(modules: Vec<String>, blocks: usize, now: f64) -> Result<Self> {
        if !(1..=4).contains(&blocks) || modules.len() < blocks || !now.is_finite() {
            return fail("Invalid source checkpoint block");
        }
        Ok(Self {
            end: now + 600.0,
            next: 0,
            blocks,
            modules,
            active: None,
            module_next: 0,
            module_results: Vec::new(),
            slot_results: Vec::new(),
        })
    }
    pub fn admit(
        &self,
        modules: &[String],
        block: usize,
        blocks: usize,
        now: f64,
    ) -> Result<(usize, usize)> {
        if self.next != block
            || self.blocks != blocks
            || self.modules != modules
            || !(1..=4).contains(&blocks)
            || block >= blocks
            || !self.end.is_finite()
            || now >= self.end
            || self.active.is_some()
        {
            return fail(
                "Source checkpoint is incomplete, expired or belongs to another partition",
            );
        }
        Ok((
            modules.len() * block / blocks,
            modules.len() * (block + 1) / blocks,
        ))
    }
    pub fn module_cursor(&self, index: usize, settled: bool) -> Result<&[ModuleResult]> {
        let first = self.modules.len() * 2 / 4;
        let last = self.modules.len() * 3 / 4;
        let count = last - first;
        let cursor = if settled {
            if index == 8 { count } else { index + 1 }
        } else {
            index
        };
        if count < 9
            || index >= 9
            || self.blocks != 4
            || self.next != if cursor == count { 3 } else { 2 }
            || self.active.is_some()
            || self.module_next != cursor
            || self.module_results.len() != cursor
            || self.slot_results.len() != index + usize::from(settled)
        {
            return fail(
                "Source module checkpoint is incomplete, repeated or belongs to another partition",
            );
        }
        for (offset, row) in self.module_results.iter().enumerate() {
            if row.module != self.modules[first + offset] || ![0, 1].contains(&row.exit) {
                return fail("Source module checkpoint has an incomplete verdict");
            }
        }
        let mut expected = self
            .module_results
            .iter()
            .take(8)
            .map(|row| row.exit)
            .collect::<Vec<_>>();
        if self.module_results.len() > 8 {
            expected.push(i32::from(
                self.module_results[8..].iter().any(|row| row.exit != 0),
            ));
        }
        if self.slot_results != expected {
            return fail("Source module checkpoint verdict does not match its settled modules");
        }
        Ok(&self.module_results)
    }
    pub fn begin_module(&mut self, module: &str) -> Result<()> {
        if self.active.is_some() {
            return fail("Unproved module cleanup blocks further execution");
        }
        self.active = Some(module.into());
        Ok(())
    }
    pub fn finish_module(&mut self, module: &str, exit: i32) -> Result<()> {
        if self.active.as_deref() != Some(module) || ![0, 1].contains(&exit) {
            return fail("Source module did not finish with a complete test verdict");
        }
        self.active = None;
        self.module_results.push(ModuleResult {
            module: module.into(),
            exit,
        });
        self.module_next = self.module_results.len();
        Ok(())
    }
}
pub fn save(path: &Path, state: &impl Serialize) -> Result<()> {
    let bytes = serde_json::to_vec(state)?;
    numera_core::storage::atomic::write_bytes(path, &bytes)?;
    Ok(())
}

/// Durable source-module protocol used on hosted Windows and available for
/// diagnostics on every platform. An executor returns only complete test
/// verdicts (0/1); interruption or uncertain cleanup leaves `active` durable.
#[allow(clippy::too_many_arguments)] // Explicit durable protocol + independently replaceable clock/executor/notice boundaries.
pub fn execute_block(
    destination: &Path,
    state: &mut Checkpoint,
    modules: &[String],
    block: usize,
    blocks: usize,
    slot: Option<usize>,
    mut now: impl FnMut() -> f64,
    mut execute: impl FnMut(&str, f64, f64) -> Result<i32>,
    mut notify: impl FnMut(&str),
) -> Result<i32> {
    let (first, last) = state.admit(modules, block, blocks, now())?;
    let (start, end) = if let Some(slot) = slot {
        if block != 2 || blocks != 4 {
            return fail("Source module checkpoints require the third of four blocks");
        }
        state.module_cursor(slot, false)?;
        (
            first + slot,
            if slot == 8 { last } else { first + slot + 1 },
        )
    } else {
        if state.module_next != 0 && (block == 2 || state.module_cursor(8, true).is_err()) {
            return fail("Partial source module checkpoint cannot repeat or advance");
        }
        (first, last)
    };
    let checkpoint = destination.join("checkpoint.json");
    let mut progress = fs::OpenOptions::new()
        .append(true)
        .create(true)
        .open(destination.join("progress.jsonl"))?;
    let mut rows = Vec::new();
    for module in &modules[start..end] {
        let remaining = state.end - now();
        if !remaining.is_finite() || remaining <= 0.0 {
            return Err(std::io::Error::new(
                std::io::ErrorKind::TimedOut,
                "Source checkpoint exhausted its single budget",
            )
            .into());
        }
        let previous = state
            .module_results
            .iter()
            .chain(rows.iter())
            .map(|row: &ModuleResult| format!("{}:{}", row.module, row.exit))
            .collect::<Vec<_>>()
            .join(",");
        notify(&format!(
            "##[notice]Source block starting modules={module} remaining={remaining:.1}s settled={}",
            if previous.is_empty() {
                "none"
            } else {
                &previous
            }
        ));
        state.begin_module(module)?;
        save(&checkpoint, state)?;
        writeln!(progress, "{}", json!({"module":module,"phase":"start"}))?;
        progress.sync_all()?;
        let exit = match execute(module, remaining, remaining.min(120.0)) {
            Ok(exit) if [0, 1].contains(&exit) => exit,
            result => {
                writeln!(
                    progress,
                    "{}",
                    json!({"module":module,"phase":"unproved","error":"NativeBoundary"})
                )?;
                progress.sync_all()?;
                notify(&format!(
                    "##[notice]Source module unproved name={module} type=NativeBoundary"
                ));
                return match result {
                    Err(error) => Err(error),
                    Ok(_) => fail("Source module interruption leaves cleanup unproved"),
                };
            }
        };
        state.active = None;
        rows.push(ModuleResult {
            module: module.clone(),
            exit,
        });
        if slot.is_some() {
            state.module_results.push(ModuleResult {
                module: module.clone(),
                exit,
            });
            state.module_next += 1;
        }
        writeln!(
            progress,
            "{}",
            json!({"module":module,"phase":"finish","exit":exit})
        )?;
        progress.sync_all()?;
        save(&checkpoint, state)?;
    }
    let exit = i32::from(rows.iter().any(|row| row.exit != 0));
    if let Some(slot) = slot {
        state.slot_results.push(exit);
        state.next = if slot == 8 { 3 } else { 2 };
    } else {
        state.next = block + 1;
    }
    save(&checkpoint, state)?;
    notify(&format!(
        "##[notice]Source block settled modules={}",
        rows.iter()
            .map(|row| format!("{}:{}", row.module, row.exit))
            .collect::<Vec<_>>()
            .join(",")
    ));
    Ok(if slot.is_some() { 0 } else { exit })
}
pub fn read_checkpoint(path: &Path) -> Result<Checkpoint> {
    Ok(serde_json::from_value(decode(&fs::read(path)?)?)?)
}
pub fn source_checkpoint(root: &Path, args: &[OsString]) -> Result<()> {
    if args.len() != 6 {
        return fail("source-checkpoint requires shard shards block blocks slot-or-all output");
    }
    let number = |index: usize| -> Result<usize> { Ok(args[index].to_string_lossy().parse()?) };
    let (shard, shards, block, blocks) = (number(0)?, number(1)?, number(2)?, number(3)?);
    let slot = if args[4] == "all" {
        None
    } else {
        Some(number(4)?)
    };
    let modules = partition(
        &targets(root)?
            .into_iter()
            .filter(|target| target.starts_with("source_"))
            .collect::<Vec<_>>(),
        shard,
        shards,
    )?;
    let destination = PathBuf::from(&args[5]);
    fs::create_dir_all(&destination)?;
    let clock = || {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|duration| duration.as_secs_f64())
            .unwrap_or(f64::INFINITY)
    };
    let checkpoint = destination.join("checkpoint.json");
    let mut state = if block == 0 && !checkpoint.exists() {
        Checkpoint::new(modules.clone(), blocks, clock())?
    } else {
        read_checkpoint(&checkpoint)?
    };
    let exit = execute_block(
        &destination,
        &mut state,
        &modules,
        block,
        blocks,
        slot,
        clock,
        |module, wall, idle| {
            let mut command = Command::new("cargo");
            command
                .arg("test")
                .arg("--manifest-path")
                .arg(root.join("engine-rust/Cargo.toml"))
                .args([
                    "--locked",
                    "--features",
                    "native-product,native-browser,test-support",
                    "--test",
                    module,
                    "--",
                    "--test-threads=2",
                    "--color=never",
                ]);
            let output = super::super::owned::run(
                root,
                &mut command,
                super::super::owned::limits(
                    Duration::from_secs_f64(wall),
                    Duration::from_secs_f64(idle),
                    8 * 1024 * 1024,
                ),
            )?
            .command;
            fs::write(destination.join(format!("{module}.stdout")), &output.stdout)?;
            let text = std::str::from_utf8(&output.stdout)?;
            if !text.lines().any(|line| line.starts_with("test result:")) {
                return fail("Source module has no completed test evidence");
            }
            if output.exit == 0 {
                super::super::coverage_inventory::validate_target_output(
                    root,
                    "engine-rust",
                    module,
                    std::env::consts::OS,
                    text,
                    0,
                )?;
            }
            match output.exit {
                0 => Ok(0),
                101 => Ok(1),
                _ => fail("Source module did not settle with a complete verdict"),
            }
        },
        |message| println!("{message}"),
    )?;
    if exit != 0 {
        return fail("Source checkpoint contains failed tests");
    }
    Ok(())
}
