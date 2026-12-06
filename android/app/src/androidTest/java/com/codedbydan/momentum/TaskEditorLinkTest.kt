// SPDX-License-Identifier: GPL-3.0-or-later
package com.codedbydan.momentum

import androidx.compose.material3.MaterialTheme
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.collectAsState
import androidx.compose.ui.platform.LocalUriHandler
import androidx.compose.ui.platform.UriHandler
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.lifecycle.SavedStateHandle
import androidx.lifecycle.viewModelScope
import androidx.test.core.app.ApplicationProvider
import androidx.test.ext.junit.runners.AndroidJUnit4
import com.codedbydan.momentum.core.TaskDraft
import com.codedbydan.momentum.core.View
import com.codedbydan.momentum.data.MomentumRepository
import com.codedbydan.momentum.ui.TaskEditor
import java.io.File
import java.util.UUID
import java.util.concurrent.CopyOnWriteArrayList
import kotlinx.coroutines.cancel
import kotlinx.coroutines.runBlocking
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith

@RunWith(AndroidJUnit4::class)
class TaskEditorLinkTest {
    @get:Rule val compose = createComposeRule()
    private val app get() = ApplicationProvider.getApplicationContext<MomentumApplication>()
    private lateinit var directory: File
    private lateinit var repository: MomentumRepository
    private lateinit var vm: MomentumViewModel

    @Test fun eachLinkButtonOpensItsOwnDestination() {
        val titleUrl = "https://example.org/title"
        val firstNoteUrl = "https://example.org/first"
        val secondNoteUrl = "https://example.org/second"
        directory = File(app.cacheDir, "task-links-${UUID.randomUUID()}")
        repository = MomentumRepository(app, directory)
        val id = runBlocking {
            repository.create(
                TaskDraft("Read $titleUrl", "INBOX_PROJECT", null, null, null,
                    0.0, "$firstNoteUrl\n$secondNoteUrl\n$titleUrl", emptyList(), emptyList()),
                View.Today,
            ).id!!
        }
        val opened = CopyOnWriteArrayList<String>()
        val handler = object : UriHandler {
            override fun openUri(uri: String) { opened.add(uri) }
        }
        compose.runOnUiThread {
            vm = MomentumViewModel(app, SavedStateHandle(), repository, {}, {})
        }
        compose.setContent {
            CompositionLocalProvider(LocalUriHandler provides handler) {
                MaterialTheme { TaskEditor(vm.state.collectAsState().value, vm) }
            }
        }
        compose.waitUntil(15_000) { !vm.state.value.loading }
        compose.runOnUiThread { vm.edit(id) }
        compose.waitUntil(15_000) {
            compose.onAllNodes(androidx.compose.ui.test.hasText(secondNoteUrl))
                .fetchSemanticsNodes().isNotEmpty()
        }
        for (url in listOf(titleUrl, firstNoteUrl, secondNoteUrl)) {
            compose.onNodeWithText(url).assertIsDisplayed().performClick()
        }
        assertEquals(listOf(titleUrl, firstNoteUrl, secondNoteUrl), opened.toList())
    }

    @After fun cleanUp() = runBlocking {
        if (::vm.isInitialized) compose.runOnUiThread { vm.viewModelScope.cancel() }
        if (::repository.isInitialized) repository.close()
        if (::directory.isInitialized) directory.deleteRecursively()
        Unit
    }
}
