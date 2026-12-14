// 压缩包的小爪子喵~ 调系统工具解压、打包
use crate::archive;
use crate::fsx;
use crate::state::*;

impl App {
    pub fn extract_selected(&mut self, to_other: bool) {
        let archives: Vec<_> = self
            .targets()
            .into_iter()
            .filter(|path| archive::is_archive(path))
            .collect();
        if archives.is_empty() {
            self.set_err("没有选中压缩包喵");
            return;
        }
        let dest_index = if to_other { self.other() } else { self.active };
        let dest = self.panes[dest_index].path.clone();
        let mut done = 0;
        let mut failed = 0;
        let mut last = String::new();
        let mut last_dir = None;
        for path in &archives {
            let name = fsx::clean(&path.file_name().unwrap_or_default().to_string_lossy());
            match archive::extract(path, &dest) {
                Ok(dir) => {
                    done += 1;
                    last_dir = Some(dir);
                }
                Err(err) => {
                    failed += 1;
                    last = format!("{name}: {err}");
                }
            }
        }
        self.reload_all();
        if let Some(dir) = last_dir {
            if let Some(pos) = self.panes[dest_index].entries.iter().position(|entry| entry.path == dir) {
                self.panes[dest_index].set_cursor(pos);
            }
        }
        if failed == 0 {
            self.set_ok(format!("喵~ 解压好了 {done} 个压缩包"));
        } else {
            self.set_err(format!("{done} 个解压好了，{failed} 个失败：{last}"));
        }
    }

    pub fn compress_selected(&mut self) {
        let targets = self.targets();
        if targets.is_empty() {
            self.set_err("没有选中任何东西喵");
            return;
        }
        let base = self.panes[self.active].path.clone();
        match archive::compress_targz(&targets, &base) {
            Ok(path) => {
                self.refresh(self.active);
                if let Some(pos) = self.panes[self.active].entries.iter().position(|entry| entry.path == path) {
                    self.panes[self.active].set_cursor(pos);
                }
                let name = fsx::clean(&path.file_name().unwrap_or_default().to_string_lossy());
                self.set_ok(format!("压缩好啦喵~ {name}"));
            }
            Err(err) => self.set_err(format!("压缩失败喵：{err}")),
        }
    }
}
