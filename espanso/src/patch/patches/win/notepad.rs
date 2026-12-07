/*
 * This file is part of espanso.
 *
 * Copyright (C) 2019-2021 Federico Terzi
 *
 * espanso is free software: you can redistribute it and/or modify
 * it under the terms of the GNU General Public License as published by
 * the Free Software Foundation, either version 3 of the License, or
 * (at your option) any later version.
 *
 * espanso is distributed in the hope that it will be useful,
 * but WITHOUT ANY WARRANTY; without even the implied warranty of
 * MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
 * GNU General Public License for more details.
 *
 * You should have received a copy of the GNU General Public License
 * along with espanso.  If not, see <https://www.gnu.org/licenses/>.
 */

use std::sync::Arc;

use espanso_config::config::Backend;

use crate::patch::patches::{PatchedConfig, Patches};
use crate::patch::PatchDefinition;

pub fn patch() -> PatchDefinition {
    PatchDefinition {
        name: module_path!().split(':').next_back().unwrap_or("unknown"),
        is_enabled: || cfg!(target_os = "windows"),
        should_patch: |app| {
            let exec = app.exec.unwrap_or_default().to_ascii_lowercase();
            let title = app.title.unwrap_or_default().to_ascii_lowercase();
            exec.contains("notepad.exe") || title.contains("notepad") || title.contains("メモ帳")
        },
        apply: |base, name| {
            Arc::new(PatchedConfig::patch(
                base,
                name,
                Patches {
                    // Store / WinUI Notepad repeats the last injected UNICODE code unit
                    // when expansions use the key backend (e.g. ":ok" -> "44444444").
                    backend: Some(Backend::Clipboard),
                    pre_paste_delay: Some(50),
                    ..Default::default()
                },
            ))
        },
    }
}
