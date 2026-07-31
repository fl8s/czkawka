use std::fmt;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ToolType {
    Duplicate,
    EmptyFolders,
    BigFiles,
    EmptyFiles,
    Temporary,
    SimilarImages,
    SameMusic,
    InvalidSymlinks,
    BrokenFiles,
    SimilarVideos,
    BadExtensions,
    BadNames,
    VideoOptimizer,
}

impl ToolType {
    pub const ALL: [ToolType; 13] = [
        ToolType::Duplicate,
        ToolType::EmptyFolders,
        ToolType::BigFiles,
        ToolType::EmptyFiles,
        ToolType::Temporary,
        ToolType::SimilarImages,
        ToolType::SameMusic,
        ToolType::InvalidSymlinks,
        ToolType::BrokenFiles,
        ToolType::SimilarVideos,
        ToolType::BadExtensions,
        ToolType::BadNames,
        ToolType::VideoOptimizer,
    ];
}

impl fmt::Display for ToolType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ToolType::Duplicate => write!(f, "Duplicate"),
            ToolType::EmptyFolders => write!(f, "Empty Folders"),
            ToolType::BigFiles => write!(f, "Big Files"),
            ToolType::EmptyFiles => write!(f, "Empty Files"),
            ToolType::Temporary => write!(f, "Temporary"),
            ToolType::SimilarImages => write!(f, "Similar Images"),
            ToolType::SameMusic => write!(f, "Same Music"),
            ToolType::InvalidSymlinks => write!(f, "Invalid Symlinks"),
            ToolType::BrokenFiles => write!(f, "Broken Files"),
            ToolType::SimilarVideos => write!(f, "Similar Videos"),
            ToolType::BadExtensions => write!(f, "Bad Extensions"),
            ToolType::BadNames => write!(f, "Bad Names"),
            ToolType::VideoOptimizer => write!(f, "Video Optimizer"),
        }
    }
}
