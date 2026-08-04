use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use filetime::{FileTime, set_file_times};
use fun_time::fun_time;
use log::{error, info, warn};
use serde::{Deserialize, Serialize};

use crate::common::dir_traversal::{DirTraversalBuilder, DirTraversalResult};
use crate::common::model::ToolType;
use crate::common::tool_data::CommonToolData;
use crate::common::traits::ResultEntry;
use crate::helpers::messages::Messages;

#[derive(Clone, Serialize, Deserialize, Debug, Default, PartialEq, Eq)]
pub struct PhotoEntry {
    pub path: PathBuf,
    pub modified_date: u64,
    pub size: u64,
    pub hash: String,
}

impl ResultEntry for PhotoEntry {
    fn get_path(&self) -> &Path {
        &self.path
    }
    fn get_modified_date(&self) -> u64 {
        self.modified_date
    }
    fn get_size(&self) -> u64 {
        self.size
    }
}

pub struct PhotoManager {
    common_data: CommonToolData,
    pub photos_grouped: Vec<Vec<PhotoEntry>>,
}

impl Default for PhotoManager {
    fn default() -> Self {
        Self::new()
    }
}

impl PhotoManager {
    pub fn new() -> Self {
        let common_data = CommonToolData::new(ToolType::PhotoManager);
        Self {
            common_data,
            photos_grouped: Vec::new(),
        }
    }

    pub fn set_included_directory(&mut self, included_directory: Vec<PathBuf>) {
        let msg = self.common_data.directories.set_included_paths(included_directory);
        self.common_data.text_messages.extend_with_another_messages(msg);
    }

    pub fn set_excluded_directory(&mut self, excluded_directory: Vec<PathBuf>) {
        let msg = self.common_data.directories.set_excluded_paths(excluded_directory);
        self.common_data.text_messages.extend_with_another_messages(msg);
    }

    pub fn set_reference_directory(&mut self, reference_directory: Vec<PathBuf>) {
        let msg = self.common_data.directories.set_reference_paths(reference_directory);
        self.common_data.text_messages.extend_with_another_messages(msg);
    }

    pub fn set_excluded_items(&mut self, excluded_items: Vec<String>) {
        let msg = self.common_data.excluded_items.set_excluded_items(excluded_items);
        self.common_data.text_messages.extend_with_another_messages(msg);
    }

    pub fn get_text_messages(&self) -> &Messages {
        &self.common_data.text_messages
    }

    pub fn get_similar_photos(&self) -> &Vec<Vec<PhotoEntry>> {
        &self.photos_grouped
    }

    #[fun_time(message = "execute_photo_manager", level = "info")]
    pub fn execute(&mut self, stop_receiver: Option<&AtomicBool>, _progress_sender: Option<&crossbeam_channel::Sender<crate::common::progress_data::ProgressData>>) {
        let stop_flag = stop_receiver.map(|b| Arc::new(AtomicBool::new(b.load(Ordering::Relaxed)))).unwrap_or_default();

        let exts = vec![
            "jpg".to_string(),
            "jpeg".to_string(),
            "png".to_string(),
            "bmp".to_string(),
            "tiff".to_string(),
            "webp".to_string(),
            "heic".to_string(),
            "heif".to_string(),
            "avif".to_string(),
            "jxl".to_string(),
            "gif".to_string(),
        ];
        let msg = self.common_data.extensions.set_allowed_extensions(exts);
        self.common_data.text_messages.extend_with_another_messages(msg);

        let mut all_files = Vec::new();

        let traversal_result = DirTraversalBuilder::new()
            .group_by(|_fe| ())
            .stop_flag(&stop_flag)
            .common_data(&self.common_data)
            .build()
            .run();

        match traversal_result {
            DirTraversalResult::SuccessFiles { grouped_file_entries, .. } => {
                for ((), paths) in grouped_file_entries {
                    for fentry in paths {
                        all_files.push(PhotoEntry {
                            path: fentry.path.clone(),
                            modified_date: fentry.modified_date,
                            size: fentry.size,
                            hash: String::new(),
                        });
                    }
                }
            }
            DirTraversalResult::Stopped => return,
        }

        let mut groups: BTreeMap<(u64, String), Vec<PhotoEntry>> = BTreeMap::new();
        for file in all_files {
            let name = file.path.file_name().unwrap_or_default().to_string_lossy().to_string();
            groups.entry((file.size, name)).or_default().push(file);
        }

        self.photos_grouped.clear();
        for (_, group) in groups {
            self.photos_grouped.push(group);
        }
    }

    pub fn move_unique_files_to_collection(&self, target_dir: &Path) {
        if !target_dir.exists() {
            let _ = fs::create_dir_all(target_dir);
        }

        for group in &self.photos_grouped {
            if group.is_empty() {
                continue;
            }
            let sacred_copy = group.first().expect("Group cannot be empty");

            let modified = sacred_copy.get_modified_date();
            let dt = chrono::DateTime::from_timestamp(modified as i64, 0).unwrap_or_default();
            let folder_name = dt.format("%Y/%m/%d").to_string();

            let dest_folder = target_dir.join(folder_name);
            let _ = fs::create_dir_all(&dest_folder);

            let file_name = sacred_copy.path.file_name().expect("File must have a name");
            let mut dest_path = dest_folder.join(file_name);

            let mut counter = 1;
            while dest_path.exists() {
                let stem = sacred_copy.path.file_stem().expect("File must have a stem").to_string_lossy();
                if let Some(ext) = sacred_copy.path.extension() {
                    dest_path = dest_folder.join(format!("{}_{}.{}", stem, counter, ext.to_string_lossy()));
                } else {
                    dest_path = dest_folder.join(format!("{stem}_{counter}"));
                }
                counter += 1;
            }

            info!("Moving unique file from {:?} to {:?}", sacred_copy.path, dest_path);

            if fs::rename(&sacred_copy.path, &dest_path).is_ok() {
                let file_time = FileTime::from_unix_time(modified as i64, 0);
                if let Err(e) = set_file_times(&dest_path, file_time, file_time) {
                    warn!("Failed to set file time for {dest_path:?}: {e}");
                }
            } else {
                error!("Failed to move file {:?} to {:?}", sacred_copy.path, dest_path);
            }
        }
    }
}
