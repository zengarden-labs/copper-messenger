//! A new device joining with the code another Copper shows (`copper device-code`):
//! `COPPER_PROFILE`-like folders come from XDG_DATA_HOME, XDG_CONFIG_HOME, XDG_CACHE_HOME.
//! Usage: join <copper-join://…>
use copper_jami::join::{Code, Join, Step};
use std::time::{Duration, Instant};

fn main() -> anyhow::Result<()> {
    anyhow::ensure!(std::env::var_os("XDG_DATA_HOME").is_some(), "set XDG_DATA_HOME: never on real data");
    let code = Code::parse(&std::env::args().nth(1).unwrap_or_default()).ok_or_else(|| anyhow::anyhow!("not a code"))?;
    let (tx, rx) = std::sync::mpsc::channel();
    copper_jami::start(0, move |e| drop(tx.send(e)))?;
    let t = Instant::now();
    let mut j = Join::start(code, &Default::default())?;
    let mut last = Step::Finding;
    loop {
        match rx.recv_timeout(Duration::from_secs(1)) {
            Ok(e) => {
                if std::env::var_os("JOIN_LOG").is_some() {
                    println!("{:5.1} s  {}", t.elapsed().as_secs_f32(), format!("{e:?}").chars().take(230).collect::<String>());
                }
                j.on_event(&e)
            }
            Err(_) => j.tick(),
        }
        if j.step != last {
            println!("{:5.1} s  {:?}", t.elapsed().as_secs_f32(), j.step);
            last = j.step.clone();
        }
        if matches!(last, Step::Done(_) | Step::Failed(_)) {
            break;
        }
    }
    std::thread::sleep(Duration::from_secs(1));
    println!("accounts here: {:?}", copper_jami::accounts()?);
    copper_jami::stop();
    Ok(())
}
