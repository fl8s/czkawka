use crossbeam_channel::{unbounded, Receiver};
use std::sync::atomic::AtomicBool;
use std::sync::Arc;
use std::path::PathBuf;
use std::thread;
use czkawka_core::common::model::{CheckingMethod, HashType};
use czkawka_core::common::traits::Search;
use czkawka_core::common::tool_data::CommonData;
use czkawka_core::re_exported::{FilterType, HashAlg};

use czkawka_core::tools::duplicate::{DuplicateFinder, DuplicateFinderParameters};
use czkawka_core::tools::empty_folder::EmptyFolder;
use czkawka_core::tools::big_file::{BigFile, BigFileParameters, SearchMode};
use czkawka_core::tools::empty_files::{EmptyFiles, EmptyFilesParameters};
use czkawka_core::tools::temporary::{Temporary, TemporaryParameters};
use czkawka_core::tools::similar_images::{SimilarImages, SimilarImagesParameters, GeometricInvariance};
use czkawka_core::tools::same_music::{SameMusic, SameMusicParameters, MusicSimilarity};
use czkawka_core::tools::invalid_symlinks::InvalidSymlinks;
use czkawka_core::tools::broken_files::{BrokenFiles, BrokenFilesParameters, CheckedTypes};
use czkawka_core::tools::similar_videos::{SimilarVideos, SimilarVideosParameters};
use czkawka_core::tools::bad_extensions::{BadExtensions, BadExtensionsParameters};
use czkawka_core::tools::bad_names::{BadNames, BadNamesParameters};
use czkawka_core::tools::video_optimizer::{VideoOptimizer, VideoOptimizerParameters, VideoTranscodeParams};

use crate::tool_type::ToolType;

pub struct Scanner {
    pub receiver: Receiver<Vec<String>>,
}

impl Scanner {
    pub fn new(dir: &str, tool_type: ToolType) -> Self {
        let (sender, receiver) = unbounded();
        let dir = dir.to_string();

        thread::spawn(move || {
            let stop_flag = Arc::new(AtomicBool::new(false));
            let mut string_results = Vec::new();

            match tool_type {
                ToolType::Duplicate => {
                    let params = DuplicateFinderParameters::new(
                        CheckingMethod::Hash,
                        HashType::Blake3,
                        false,
                        0,
                        0,
                        false
                    );
                    let mut df = DuplicateFinder::new(params);
                    df.set_included_paths(vec![PathBuf::from(dir)]);
                    df.search(&stop_flag, None);

                    let results = df.get_files_sorted_by_hash();
                    for (_hash, groups) in results {
                        for group in groups {
                            for entry in group {
                                string_results.push(entry.path.to_string_lossy().to_string());
                            }
                        }
                    }
                }
                ToolType::EmptyFolders => {
                    let mut ef = EmptyFolder::new();
                    ef.set_included_paths(vec![PathBuf::from(dir)]);
                    ef.search(&stop_flag, None);

                    let results = ef.get_empty_folder_list();
                    for (path, _) in results {
                        string_results.push(path.to_string());
                    }
                }
                ToolType::BigFiles => {
                    let params = BigFileParameters::new(50, SearchMode::BiggestFiles);
                    let mut bf = BigFile::new(params);
                    bf.set_included_paths(vec![PathBuf::from(dir)]);
                    bf.search(&stop_flag, None);

                    let results = bf.get_big_files();
                    for entry in results {
                        string_results.push(entry.path.to_string_lossy().to_string());
                    }
                }
                ToolType::EmptyFiles => {
                    let mut ef = EmptyFiles::new(EmptyFilesParameters::default());
                    ef.set_included_paths(vec![PathBuf::from(dir)]);
                    ef.search(&stop_flag, None);

                    let results = ef.get_empty_files();
                    for entry in results {
                        string_results.push(entry.path.to_string_lossy().to_string());
                    }
                }
                ToolType::Temporary => {
                    let mut tf = Temporary::new(TemporaryParameters::default());
                    tf.set_included_paths(vec![PathBuf::from(dir)]);
                    tf.search(&stop_flag, None);

                    let results = tf.get_temporary_files();
                    for entry in results {
                        string_results.push(entry.path.to_string_lossy().to_string());
                    }
                }
                ToolType::SimilarImages => {
                    let mut si = SimilarImages::new(SimilarImagesParameters::new(
                        0,
                        8,
                        HashAlg::Gradient,
                        FilterType::Lanczos3,
                        false,
                        false,
                        GeometricInvariance::Off,
                    ));
                    si.set_included_paths(vec![PathBuf::from(dir)]);
                    si.search(&stop_flag, None);

                    let results = si.get_similar_images();
                    for group in results {
                        for entry in group {
                            string_results.push(entry.path.to_string_lossy().to_string());
                        }
                    }
                }
                ToolType::SameMusic => {
                    let mut sm = SameMusic::new(SameMusicParameters::new(
                        MusicSimilarity::TRACK_TITLE,
                        false,
                        CheckingMethod::AudioTags,
                        0.0,
                        0.0,
                        false,
                    ));
                    sm.set_included_paths(vec![PathBuf::from(dir)]);
                    sm.search(&stop_flag, None);

                    let results = sm.get_duplicated_music_entries();
                    for group in results {
                        for entry in group {
                            string_results.push(entry.path.to_string_lossy().to_string());
                        }
                    }
                }
                ToolType::InvalidSymlinks => {
                    let mut is = InvalidSymlinks::new();
                    is.set_included_paths(vec![PathBuf::from(dir)]);
                    is.search(&stop_flag, None);

                    let results = is.get_invalid_symlinks();
                    for entry in results {
                        string_results.push(entry.path.to_string_lossy().to_string());
                    }
                }
                ToolType::BrokenFiles => {
                    let mut bf = BrokenFiles::new(BrokenFilesParameters::new(CheckedTypes::AUDIO));
                    bf.set_included_paths(vec![PathBuf::from(dir)]);
                    bf.search(&stop_flag, None);

                    let results = bf.get_broken_files();
                    for entry in results {
                        string_results.push(entry.path.to_string_lossy().to_string());
                    }
                }
                ToolType::SimilarVideos => {
                    let mut sv = SimilarVideos::new(SimilarVideosParameters::new(
                        10,
                        false,
                        false,
                        0,
                        0,
                        false,
                        0,
                        0.0,
                        0.0,
                        0.0,
                        false,
                        0,
                        false,
                        0,
                        false,
                        0.0,
                        0.0,
                        0.0,
                        0,
                    ));
                    sv.set_included_paths(vec![PathBuf::from(dir)]);
                    sv.search(&stop_flag, None);

                    let results = sv.get_similar_videos();
                    for group in results {
                        for entry in group {
                            string_results.push(entry.path.to_string_lossy().to_string());
                        }
                    }
                }
                ToolType::BadExtensions => {
                    let mut be = BadExtensions::new(BadExtensionsParameters::default());
                    be.set_included_paths(vec![PathBuf::from(dir)]);
                    be.search(&stop_flag, None);

                    let results = be.get_bad_extensions_files();
                    for entry in results {
                        string_results.push(entry.path.to_string_lossy().to_string());
                    }
                }
                ToolType::BadNames => {
                    let mut bn = BadNames::new(BadNamesParameters::default());
                    bn.set_included_paths(vec![PathBuf::from(dir)]);
                    bn.search(&stop_flag, None);

                    let results = bn.get_bad_names_files();
                    for entry in results {
                        string_results.push(entry.path.to_string_lossy().to_string());
                    }
                }
                ToolType::VideoOptimizer => {
                    let mut vo = VideoOptimizer::new(VideoOptimizerParameters::VideoTranscode(VideoTranscodeParams::new(
                        vec![],
                        false,
                        0,
                        false,
                        0,
                    )));
                    vo.set_included_paths(vec![PathBuf::from(dir)]);
                    vo.search(&stop_flag, None);

                    let results_transcode = vo.get_video_transcode_entries();
                    for entry in results_transcode {
                        string_results.push(entry.path.to_string_lossy().to_string());
                    }
                    let results_crop = vo.get_video_crop_entries();
                    for entry in results_crop {
                        string_results.push(entry.path.to_string_lossy().to_string());
                    }
                }
            }

            let _ = sender.send(string_results);
        });

        Scanner { receiver }
    }
}
