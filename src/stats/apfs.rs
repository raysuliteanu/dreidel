// SPDX-License-Identifier: GPL-3.0-only

//! APFS container capacity and volume-to-mount mapping for Disk detail.

use std::{collections::HashMap, process::Command, sync::Arc};

use anyhow::{Context, Result, ensure};
use serde::Deserialize;

use super::snapshots::{ApfsContainerSnapshot, ApfsVolumeSnapshot};

pub(super) type ApfsByMount = HashMap<String, Arc<ApfsContainerSnapshot>>;

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct ContainerList {
    containers: Vec<Container>,
}

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct Container {
    container_reference: String,
    capacity_ceiling: u64,
    capacity_free: u64,
    volumes: Vec<Volume>,
}

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct Volume {
    device_identifier: String,
    name: Option<String>,
    capacity_in_use: u64,
    #[serde(default)]
    roles: Vec<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct DiskList {
    all_disks_and_partitions: Vec<Disk>,
}

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct Disk {
    #[serde(rename = "APFSVolumes", default)]
    apfs_volumes: Vec<MountedVolume>,
}

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct MountedVolume {
    device_identifier: String,
    mount_point: Option<String>,
    #[serde(default)]
    mounted_snapshots: Vec<MountedSnapshot>,
}

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct MountedSnapshot {
    snapshot_mount_point: String,
}

fn diskutil(args: &[&str]) -> Result<Vec<u8>> {
    let output = Command::new("/usr/sbin/diskutil")
        .args(args)
        .output()
        .context("run diskutil")?;
    ensure!(
        output.status.success(),
        "diskutil exited with {}",
        output.status
    );
    Ok(output.stdout)
}

pub(super) fn collect() -> Result<ApfsByMount> {
    let containers = diskutil(&["apfs", "list", "-plist"]).context("list APFS containers")?;
    let disks = diskutil(&["list", "-plist"]).context("list APFS mounts")?;
    parse(&containers, &disks)
}

fn parse(containers: &[u8], disks: &[u8]) -> Result<ApfsByMount> {
    let containers: ContainerList =
        plist::from_bytes(containers).context("parse APFS containers")?;
    let disks: DiskList = plist::from_bytes(disks).context("parse APFS mounts")?;
    let mounts: HashMap<_, _> = disks
        .all_disks_and_partitions
        .into_iter()
        .flat_map(|disk| disk.apfs_volumes)
        .map(|volume| (volume.device_identifier.clone(), volume))
        .collect();

    let mut by_mount = HashMap::new();
    for mut container in containers.containers {
        container
            .volumes
            .sort_by_key(|volume| !volume.roles.iter().any(|role| role == "Data"));
        let mut paths = Vec::new();
        let volumes = container
            .volumes
            .into_iter()
            .map(|volume| {
                let mount = mounts.get(&volume.device_identifier);
                let snapshot_paths = mount
                    .into_iter()
                    .flat_map(|m| m.mounted_snapshots.iter().map(|s| &s.snapshot_mount_point));
                let mount_point = mount.and_then(|m| m.mount_point.as_ref());
                paths.extend(mount_point.into_iter().chain(snapshot_paths.clone()));
                ApfsVolumeSnapshot {
                    name: volume.name.unwrap_or(volume.device_identifier),
                    mount_point: mount_point
                        .or_else(|| snapshot_paths.into_iter().next())
                        .cloned(),
                    used_bytes: volume.capacity_in_use,
                }
            })
            .collect();
        let snapshot = Arc::new(ApfsContainerSnapshot {
            name: container.container_reference,
            total_bytes: container.capacity_ceiling,
            free_bytes: container.capacity_free,
            volumes,
        });
        for path in paths {
            by_mount.insert(path.clone(), Arc::clone(&snapshot));
        }
    }
    Ok(by_mount)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_system_snapshot_and_data_mount_to_one_container() {
        let containers = br#"<plist version="1.0"><dict><key>Containers</key><array><dict>
          <key>ContainerReference</key><string>disk3</string>
          <key>CapacityCeiling</key><integer>1000</integer>
          <key>CapacityFree</key><integer>600</integer>
          <key>Volumes</key><array>
            <dict><key>DeviceIdentifier</key><string>disk3s1</string>
              <key>Name</key><string>Macintosh HD</string>
              <key>CapacityInUse</key><integer>50</integer></dict>
            <dict><key>DeviceIdentifier</key><string>disk3s5</string>
              <key>Name</key><string>Data</string>
              <key>Roles</key><array><string>Data</string></array>
              <key>CapacityInUse</key><integer>350</integer></dict>
          </array>
        </dict></array></dict></plist>"#;
        let disks = br#"<plist version="1.0"><dict><key>AllDisksAndPartitions</key><array><dict>
          <key>APFSVolumes</key><array>
            <dict><key>DeviceIdentifier</key><string>disk3s1</string>
              <key>MountedSnapshots</key><array><dict>
                <key>SnapshotMountPoint</key><string>/</string>
              </dict></array></dict>
            <dict><key>DeviceIdentifier</key><string>disk3s1s1</string>
              <key>MountPoint</key><string>/</string></dict>
            <dict><key>DeviceIdentifier</key><string>disk3s5</string>
              <key>MountPoint</key><string>/System/Volumes/Data</string></dict>
          </array>
        </dict></array></dict></plist>"#;
        let mounts = parse(containers, disks).expect("diskutil plists should parse");
        let root = &mounts["/"];
        assert!(Arc::ptr_eq(root, &mounts["/System/Volumes/Data"]));
        assert_eq!(root.free_bytes, 600);
        assert_eq!(
            root.volumes.len(),
            2,
            "snapshot must not add a second system row"
        );
        assert_eq!(
            root.volumes[0].mount_point.as_deref(),
            Some("/System/Volumes/Data")
        );
        assert_eq!(root.volumes[0].used_bytes, 350);
        assert_eq!(root.volumes[1].mount_point.as_deref(), Some("/"));
    }
}
