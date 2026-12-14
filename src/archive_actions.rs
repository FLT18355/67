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

    pub fn compress_cycle(&mut self, delta: isize) {
        if let Modal::Compress(dialog) = &mut self.modal {
            let all = archive::CompressFormat::ALL;
            let index = all.iter().position(|format| *format == dialog.format).unwrap_or(0) as isize;
            let next = (index + delta).rem_euclid(all.len() as isize) as usize;
            dialog.format = all[next];
            dialog.error = None;
        }
    }

    pub fn apply_compress(&mut self) {
        let modal = std::mem::replace(&mut self.modal, Modal::None);
        let Modal::Compress(dialog) = modal else { return };
        let stem: String = dialog.chars.iter().collect();
        if stem.trim().is_empty() || stem.contains('/') || stem.chars().any(char::is_control) {
            let mut dialog = dialog;
            dialog.error = Some("这个名字不能用来做压缩包喵".into());
            self.modal = Modal::Compress(dialog);
            return;
        }
        let display = archive::filename(&stem, dialog.format);
        match archive::compress(&dialog.sources, &dialog.base, &stem, dialog.format) {
            Ok(path) => {
                self.refresh(self.active);
                if let Some(pos) = self.panes[self.active].entries.iter().position(|entry| entry.path == path) {
                    self.panes[self.active].set_cursor(pos);
                }
                self.set_ok(format!("压缩好啦喵~ {}", fsx::clean(&display)));
            }
            Err(err) => {
                let mut dialog = dialog;
                dialog.error = Some(err);
                self.modal = Modal::Compress(dialog);
            }
        }
    }
}
