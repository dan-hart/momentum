// SPDX-License-Identifier: GPL-3.0-or-later
package com.codedbydan.momentum.data

import java.io.File
import java.io.IOException
import java.io.InputStream
import java.security.MessageDigest
import java.nio.file.Files
import java.nio.file.LinkOption

internal enum class BackupDestination { Verified, ReadbackUnavailable, Mismatch }

private const val backupScratchId = "[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}"
private val backupScratchName = Regex("""(?:import|export)-$backupScratchId\.json|\.momentum-backup-$backupScratchId\.tmp""")

/** Only erase Momentum's transfer files, including interrupted Rust export staging. */
internal fun eraseBackupScratchFiles(directory: File) {
    val root = directory.toPath()
    if (Files.notExists(root)) return
    Files.newDirectoryStream(root).use { entries ->
        for (file in entries) {
            if (backupScratchName.matches(file.fileName.toString()) && !Files.isDirectory(file, LinkOption.NOFOLLOW_LINKS)) {
                Files.deleteIfExists(file)
            }
        }
    }
}


internal fun verifyBackupDestination(source: File, openDestination: () -> InputStream?): BackupDestination {
    val expected = source.inputStream().use { it.sha256() }
    val actual = try {
        openDestination()?.use { it.sha256() }
    } catch(_: SecurityException) {
        null
    } catch(_: IOException) {
        null
    }
    return when {
        actual == null -> BackupDestination.ReadbackUnavailable
        expected.contentEquals(actual) -> BackupDestination.Verified
        else -> BackupDestination.Mismatch
    }
}

private fun InputStream.sha256(): ByteArray {
    val digest = MessageDigest.getInstance("SHA-256")
    val buffer = ByteArray(8192)
    while(true) {
        val count = read(buffer)
        if(count == -1) return digest.digest()
        digest.update(buffer, 0, count)
    }
}
