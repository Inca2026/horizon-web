//! The browser's stand-ins for `cap_std` and `cap_fs_ext`, which need an operating system's
//! directory handles. A file that opens folders as capabilities imports these in their place
//! (`use horizon_client::web_cap::{cap_std, cap_fs_ext};`) and keeps its code. The page's files
//! are `horizon_os::fs`'s virtual filesystem, which has no links, so a folder is its path: what
//! the handles guard against (a link or a renamed folder redirecting an open) can't happen there.

pub mod cap_std {
    /// Leave to open any folder by its path (`cap_std::ambient_authority`).
    #[derive(Clone, Copy, Debug)]
    pub struct AmbientAuthority;

    pub fn ambient_authority() -> AmbientAuthority {
        AmbientAuthority
    }

    pub mod time {
        /// `cap_std::time::SystemTime::from_std`: the page has one clock, `horizon_os::time`'s.
        pub struct SystemTime;

        impl SystemTime {
            pub fn from_std(time: horizon_os::time::SystemTime) -> horizon_os::time::SystemTime {
                time
            }
        }
    }

    pub mod fs {
        pub use horizon_os::fs::{DirEntry, Metadata, ReadDir};
        use std::io::{self, Read, Seek, SeekFrom, Write};
        use std::path::{Path, PathBuf};

        /// An open folder: its path.
        #[derive(Debug)]
        pub struct Dir {
            path: PathBuf,
        }

        fn not_a_folder(path: &Path) -> io::Error {
            io::Error::new(
                io::ErrorKind::NotADirectory,
                format!("{}: not a folder", path.display()),
            )
        }

        impl Dir {
            fn at(path: PathBuf) -> io::Result<Self> {
                let metadata = horizon_os::fs::metadata(&path)?;
                if metadata.is_dir() {
                    Ok(Self { path })
                } else {
                    Err(not_a_folder(&path))
                }
            }

            pub fn open_ambient_dir(
                path: impl AsRef<Path>,
                _: super::AmbientAuthority,
            ) -> io::Result<Self> {
                Self::at(path.as_ref().to_path_buf())
            }

            pub fn open_dir(&self, name: impl AsRef<Path>) -> io::Result<Self> {
                Self::at(self.path.join(name))
            }

            pub fn create_dir(&self, name: impl AsRef<Path>) -> io::Result<()> {
                horizon_os::fs::create_dir(self.path.join(name))
            }

            pub fn create_dir_with(
                &self,
                name: impl AsRef<Path>,
                builder: &DirBuilder,
            ) -> io::Result<()> {
                let path = self.path.join(name);
                if builder.recursive {
                    horizon_os::fs::create_dir_all(path)
                } else {
                    horizon_os::fs::create_dir(path)
                }
            }

            pub fn metadata(&self, name: impl AsRef<Path>) -> io::Result<Metadata> {
                horizon_os::fs::metadata(self.path.join(name))
            }

            pub fn symlink_metadata(&self, name: impl AsRef<Path>) -> io::Result<Metadata> {
                horizon_os::fs::symlink_metadata(self.path.join(name))
            }

            pub fn dir_metadata(&self) -> io::Result<Metadata> {
                horizon_os::fs::metadata(&self.path)
            }

            pub fn open_with(
                &self,
                name: impl AsRef<Path>,
                options: &OpenOptions,
            ) -> io::Result<File> {
                options.0.open(self.path.join(name)).map(File)
            }

            pub fn open(&self, name: impl AsRef<Path>) -> io::Result<File> {
                horizon_os::fs::File::open(self.path.join(name)).map(File)
            }

            pub fn entries(&self) -> io::Result<ReadDir> {
                horizon_os::fs::read_dir(&self.path)
            }

            pub fn read_dir(&self, name: impl AsRef<Path>) -> io::Result<ReadDir> {
                horizon_os::fs::read_dir(self.path.join(name))
            }

            pub fn rename(
                &self,
                from: impl AsRef<Path>,
                to_dir: &Dir,
                to: impl AsRef<Path>,
            ) -> io::Result<()> {
                horizon_os::fs::rename(self.path.join(from), to_dir.path.join(to))
            }

            /// `rename` that refuses to replace a file already at `to` (rustix's
            /// `RenameFlags::NOREPLACE` on native). The page and the workers share one
            /// filesystem, so nothing appears between the check and the move.
            pub fn rename_noreplace(
                &self,
                from: impl AsRef<Path>,
                to_dir: &Dir,
                to: impl AsRef<Path>,
            ) -> io::Result<()> {
                let to = to_dir.path.join(to);
                if horizon_os::fs::metadata(&to).is_ok() {
                    return Err(io::ErrorKind::AlreadyExists.into());
                }
                horizon_os::fs::rename(self.path.join(from), to)
            }

            pub fn remove_file(&self, name: impl AsRef<Path>) -> io::Result<()> {
                horizon_os::fs::remove_file(self.path.join(name))
            }

            pub fn remove_dir(&self, name: impl AsRef<Path>) -> io::Result<()> {
                horizon_os::fs::remove_dir(self.path.join(name))
            }

            pub fn remove_dir_all(&self, name: impl AsRef<Path>) -> io::Result<()> {
                horizon_os::fs::remove_dir_all(self.path.join(name))
            }

            /// Removes this folder, which must be empty.
            pub fn remove_open_dir(self) -> io::Result<()> {
                horizon_os::fs::remove_dir(&self.path)
            }
        }

        impl super::super::cap_fs_ext::DirExt for Dir {
            fn open_dir_nofollow(&self, name: impl AsRef<Path>) -> io::Result<Dir> {
                self.open_dir(name)
            }
        }

        /// `cap_std::fs::DirBuilder`.
        #[derive(Debug, Default)]
        pub struct DirBuilder {
            recursive: bool,
        }

        impl DirBuilder {
            pub fn new() -> Self {
                Self::default()
            }

            pub fn recursive(&mut self, recursive: bool) -> &mut Self {
                self.recursive = recursive;
                self
            }
        }

        /// `cap_std::fs::OpenOptions`: `horizon_os::fs`'s, opened relative to a [`Dir`].
        #[derive(Clone, Debug)]
        pub struct OpenOptions(horizon_os::fs::OpenOptions);

        impl Default for OpenOptions {
            fn default() -> Self {
                Self::new()
            }
        }

        impl OpenOptions {
            pub fn new() -> Self {
                Self(horizon_os::fs::OpenOptions::new())
            }
            pub fn read(&mut self, v: bool) -> &mut Self {
                self.0.read(v);
                self
            }
            pub fn write(&mut self, v: bool) -> &mut Self {
                self.0.write(v);
                self
            }
            pub fn append(&mut self, v: bool) -> &mut Self {
                self.0.append(v);
                self
            }
            pub fn truncate(&mut self, v: bool) -> &mut Self {
                self.0.truncate(v);
                self
            }
            pub fn create(&mut self, v: bool) -> &mut Self {
                self.0.create(v);
                self
            }
            pub fn create_new(&mut self, v: bool) -> &mut Self {
                self.0.create_new(v);
                self
            }
        }

        impl super::super::cap_fs_ext::OpenOptionsFollowExt for OpenOptions {
            /// The page's files have no links to follow.
            fn follow(&mut self, _: super::super::cap_fs_ext::FollowSymlinks) -> &mut Self {
                self
            }
        }

        /// A file opened through a [`Dir`]: `horizon_os::fs`'s.
        #[derive(Debug)]
        pub struct File(horizon_os::fs::File);

        impl File {
            pub fn from_std(file: horizon_os::fs::File) -> Self {
                Self(file)
            }
            pub fn into_std(self) -> horizon_os::fs::File {
                self.0
            }
            pub fn metadata(&self) -> io::Result<Metadata> {
                self.0.metadata()
            }
            pub fn sync_all(&self) -> io::Result<()> {
                self.0.sync_all()
            }
            pub fn sync_data(&self) -> io::Result<()> {
                self.0.sync_data()
            }
            pub fn set_len(&self, len: u64) -> io::Result<()> {
                self.0.set_len(len)
            }
        }

        impl Read for File {
            fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
                self.0.read(buf)
            }
        }

        impl Write for File {
            fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
                self.0.write(buf)
            }
            fn flush(&mut self) -> io::Result<()> {
                self.0.flush()
            }
        }

        impl Seek for File {
            fn seek(&mut self, pos: SeekFrom) -> io::Result<u64> {
                self.0.seek(pos)
            }
        }
    }
}

pub mod cap_fs_ext {
    use std::io;
    use std::path::Path;

    /// Whether an open follows a link in its last component: the page's files have none.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum FollowSymlinks {
        Yes,
        No,
    }

    pub trait OpenOptionsFollowExt {
        fn follow(&mut self, follow: FollowSymlinks) -> &mut Self;
    }

    pub trait DirExt {
        fn open_dir_nofollow(&self, name: impl AsRef<Path>) -> io::Result<super::cap_std::fs::Dir>;
    }
}
