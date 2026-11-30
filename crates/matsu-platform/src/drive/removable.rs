//! Whether a block device is a removable drive, from sysfs (Linux).
//!
//! Sakura asks `GetDriveType` for `DRIVE_REMOVABLE` (`IsLocalDrive`, `sakura_core/util/file.cpp`);
//! Linux has no such call, so the answer is read from `/sys/dev/block/<major>:<minor>`
//! (the kernel's `Documentation/ABI/stable/sysfs-block`):
//!
//! * the entry is a symbolic link to the device's folder; a partition (it has a `partition` file)
//!   is a folder inside its disk's folder, so the disk is the parent;
//! * the disk's `removable` file is `1` for media that can be taken out (a USB stick, an SD card
//!   reader, a CD-ROM);
//! * a USB hard disk or a card reader can say `0`, so the disk also counts when its resolved
//!   path goes through a USB bus folder (`.../usb1/1-2/...`);
//! * a device-mapper device (LVM, dm-crypt) or an md array has no bus of its own: the devices under
//!   it are the entries of its `slaves/` folder, and it is removable when any of them is.
//!
//! Anything that cannot be read answers "no": the file counts as local, as before.

use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

/// How deep `slaves/` is followed (dm-crypt over LVM over md is 3).
const MAX_DEPTH: usize = 8;

/// The major and minor numbers of a `st_dev` (glibc's `gnu_dev_major` and `gnu_dev_minor`: the
/// layout of Linux's `dev_t`, the same on musl).
pub(super) fn major_minor(dev: u64) -> (u64, u64) {
    let major = ((dev >> 8) & 0xfff) | ((dev >> 32) & !0xfff);
    let minor = (dev & 0xff) | ((dev >> 12) & !0xff);
    (major, minor)
}

/// Whether the block device `major:minor` is removable. `sys` is the sysfs root (`/sys`).
pub(super) fn is_removable(sys: &Path, major: u64, minor: u64) -> bool {
    // Canonical, so that the "through a USB bus" test sees only the folders below the root.
    let Ok(root) = sys.canonicalize() else {
        return false;
    };
    let entry = root.join("dev/block").join(format!("{major}:{minor}"));
    let mut seen = HashSet::new();
    device_is_removable(&root, &entry, 0, &mut seen)
}

fn device_is_removable(
    root: &Path,
    entry: &Path,
    depth: usize,
    seen: &mut HashSet<PathBuf>,
) -> bool {
    if depth > MAX_DEPTH {
        return false;
    }
    let Ok(device) = entry.canonicalize() else {
        return false;
    };
    // A device reached twice (two slaves on one disk) is judged once; this also stops a loop.
    if !seen.insert(device.clone()) {
        return false;
    }
    // A partition lives inside its disk's folder.
    let disk = if device.join("partition").exists() {
        match device.parent() {
            Some(parent) => parent,
            None => return false,
        }
    } else {
        device.as_path()
    };
    if fs::read_to_string(disk.join("removable")).is_ok_and(|text| text.trim() == "1") {
        return true;
    }
    if goes_through_usb(root, disk) {
        return true;
    }
    let Ok(slaves) = fs::read_dir(disk.join("slaves")) else {
        return false;
    };
    slaves
        .flatten()
        .any(|slave| device_is_removable(root, &slave.path(), depth + 1, seen))
}

/// Whether a folder of `disk`'s path (below `root`) is a USB bus: `usb` and a number (`usb1`).
fn goes_through_usb(root: &Path, disk: &Path) -> bool {
    let Ok(below) = disk.strip_prefix(root) else {
        return false;
    };
    below.components().any(|part| {
        part.as_os_str()
            .to_str()
            .and_then(|name| name.strip_prefix("usb"))
            .is_some_and(|number| !number.is_empty() && number.bytes().all(|b| b.is_ascii_digit()))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::symlink;

    /// A fake sysfs: `devices/...` holds the real folders, `dev/block/M:N` links to them.
    struct Fake {
        dir: tempfile::TempDir,
    }

    impl Fake {
        fn new() -> Self {
            let dir = tempfile::tempdir().unwrap();
            fs::create_dir_all(dir.path().join("dev/block")).unwrap();
            Self { dir }
        }

        fn root(&self) -> &Path {
            self.dir.path()
        }

        /// A folder below `devices/`, with the files `files` (name, text).
        fn device(&self, path: &str, files: &[(&str, &str)]) -> PathBuf {
            let folder = self.dir.path().join("devices").join(path);
            fs::create_dir_all(&folder).unwrap();
            for (name, text) in files {
                fs::write(folder.join(name), text).unwrap();
            }
            folder
        }

        /// `dev/block/major:minor`, a link to the folder (the kernel's links are relative; the
        /// resolving is the same).
        fn link(&self, major: u64, minor: u64, folder: &Path) {
            let link = self.dir.path().join(format!("dev/block/{major}:{minor}"));
            symlink(folder, link).unwrap();
        }
    }

    #[test]
    fn a_partition_of_a_removable_disk() {
        let fake = Fake::new();
        let disk = "pci0000:00/0000:00:14.0/host6/target6:0:0/6:0:0:0/block/sdb";
        fake.device(disk, &[("removable", "1\n")]);
        let part = fake.device(&format!("{disk}/sdb1"), &[("partition", "1\n")]);
        fake.link(8, 17, &part);
        assert!(is_removable(fake.root(), 8, 17));
    }

    #[test]
    fn a_usb_disk_that_says_it_is_not_removable() {
        let fake = Fake::new();
        let disk = "pci0000:00/0000:00:14.0/usb2/2-1/2-1:1.0/host7/target7:0:0/7:0:0:0/block/sdc";
        fake.device(disk, &[("removable", "0\n")]);
        let part = fake.device(&format!("{disk}/sdc1"), &[("partition", "1\n")]);
        fake.link(8, 33, &part);
        assert!(is_removable(fake.root(), 8, 33));
    }

    #[test]
    fn an_internal_nvme_disk() {
        let fake = Fake::new();
        let disk = "pci0000:00/0000:00:1d.0/0000:3d:00.0/nvme/nvme0/nvme0n1";
        fake.device(disk, &[("removable", "0\n")]);
        let part = fake.device(&format!("{disk}/nvme0n1p2"), &[("partition", "2\n")]);
        fake.link(259, 2, &part);
        assert!(!is_removable(fake.root(), 259, 2));
    }

    #[test]
    fn a_folder_named_like_usb_but_not_a_bus_is_not_one() {
        let fake = Fake::new();
        let disk = fake.device("pci0000:00/usbhub/usb/block/sdd", &[("removable", "0\n")]);
        fake.link(8, 48, &disk);
        assert!(!is_removable(fake.root(), 8, 48));
    }

    #[test]
    fn dm_crypt_over_a_usb_partition() {
        let fake = Fake::new();
        let disk = "pci0000:00/usb1/1-1/1-1:1.0/host6/target6:0:0/6:0:0:0/block/sdb";
        fake.device(disk, &[("removable", "0\n")]);
        let part = fake.device(&format!("{disk}/sdb1"), &[("partition", "1\n")]);
        let dm = fake.device("virtual/block/dm-0", &[("removable", "0\n")]);
        fs::create_dir_all(dm.join("slaves")).unwrap();
        symlink(&part, dm.join("slaves/sdb1")).unwrap();
        fake.link(254, 0, &dm);
        assert!(is_removable(fake.root(), 254, 0));
    }

    #[test]
    fn dm_over_an_internal_disk_is_not_removable() {
        let fake = Fake::new();
        let disk = "pci0000:00/0000:00:1d.0/nvme/nvme0/nvme0n1";
        fake.device(disk, &[("removable", "0\n")]);
        let part = fake.device(&format!("{disk}/nvme0n1p3"), &[("partition", "3\n")]);
        let dm = fake.device("virtual/block/dm-1", &[("removable", "0\n")]);
        fs::create_dir_all(dm.join("slaves")).unwrap();
        symlink(&part, dm.join("slaves/nvme0n1p3")).unwrap();
        fake.link(254, 1, &dm);
        assert!(!is_removable(fake.root(), 254, 1));
    }

    #[test]
    fn a_slaves_loop_ends() {
        let fake = Fake::new();
        let dm = fake.device("virtual/block/dm-2", &[("removable", "0\n")]);
        fs::create_dir_all(dm.join("slaves")).unwrap();
        symlink(&dm, dm.join("slaves/itself")).unwrap();
        fake.link(254, 2, &dm);
        assert!(!is_removable(fake.root(), 254, 2));
    }

    #[test]
    fn a_missing_or_broken_tree_is_not_known() {
        let fake = Fake::new();
        // No entry for the device.
        assert!(!is_removable(fake.root(), 8, 1));
        // A link to nowhere.
        symlink("../devices/gone", fake.root().join("dev/block/8:2")).unwrap();
        assert!(!is_removable(fake.root(), 8, 2));
        // No sysfs at all.
        assert!(!is_removable(&fake.root().join("no-such-root"), 8, 1));
        // A disk whose `removable` is not a number.
        let disk = fake.device("pci0000:00/block/sde", &[("removable", "x")]);
        fake.link(8, 64, &disk);
        assert!(!is_removable(fake.root(), 8, 64));
    }

    #[test]
    fn major_and_minor_of_a_device_number() {
        // `makedev(8, 17)`, `makedev(259, 2)` and a minor above 255 (`makedev(8, 0x10001)`).
        assert_eq!(major_minor(0x811), (8, 17));
        assert_eq!(major_minor(0x1_0302), (259, 2));
        assert_eq!(major_minor(0x1000_0801), (8, 0x1_0001));
    }

    #[test]
    fn the_real_sysfs_returns_for_the_root_folder() {
        use std::os::unix::fs::MetadataExt;
        let dev = fs::metadata("/").unwrap().dev();
        let (major, minor) = major_minor(dev);
        // Only that it returns: a CI runner can be a VM, a container or a stick.
        let _ = is_removable(Path::new("/sys"), major, minor);
    }
}
