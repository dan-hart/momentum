// SPDX-License-Identifier: GPL-3.0-or-later
package com.codedbydan.momentum

import androidx.compose.ui.test.*
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.lifecycle.SavedStateHandle
import androidx.test.core.app.ApplicationProvider
import androidx.test.espresso.Espresso.pressBack
import com.codedbydan.momentum.core.AccomplishmentPeriod
import com.codedbydan.momentum.core.TaskDraft
import com.codedbydan.momentum.core.View
import com.codedbydan.momentum.data.MomentumRepository
import com.codedbydan.momentum.ui.MomentumApp
import kotlinx.coroutines.runBlocking
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Rule
import org.junit.Test
import java.io.File
import java.util.UUID

class AccomplishmentsUiTest {
    @get:Rule val compose = createComposeRule()
    private val app get() = ApplicationProvider.getApplicationContext<MomentumApplication>()

    @Test fun permissionGatesTheReadOnlyHistoryAndEveryPeriodIsSelectable(): Unit = runBlocking {
        val repo = MomentumRepository(app, File(app.cacheDir, "accomplishments-${UUID.randomUUID()}"))
        var mounted: MomentumViewModel? = null
        try {
            val taskTitle = "Accomplishments completed task"
            val inbox = View.Project("INBOX_PROJECT")
            val id = repo.create(TaskDraft(taskTitle, inbox.id, null, null, null, 0.0, "", emptyList(), emptyList()), inbox).id!!
            repo.read { toggleDone(id) }
            assertFalse(repo.settings().accomplishments)
            assertNull(repo.accomplishments(AccomplishmentPeriod.DAY, 0, 1u))

            val vm = compose.runOnUiThread {
                MomentumViewModel(app, SavedStateHandle(), repo, {}, {}).also { mounted = it }
            }
            compose.setContent { MomentumApp(vm) }
            compose.waitUntil(10_000) { !vm.state.value.loading }
            val title = app.getString(R.string.accomplishments)
            val lists = app.getString(R.string.lists)
            compose.onNodeWithContentDescription(lists).performClick()
            compose.onNodeWithText(title).assertDoesNotExist()
            pressBack()

            compose.runOnUiThread { vm.openSettingsDestination("tasks.accomplishments") }
            compose.onNodeWithContentDescription(title).performScrollTo().assertIsOff().performClick()
            compose.waitUntil(10_000) { vm.state.value.snapshot?.settings?.accomplishments == true }
            compose.runOnUiThread { vm.tab(Tab.Today) }
            compose.waitUntil(10_000) { !vm.state.value.loading }
            compose.onNodeWithContentDescription(lists).performClick()
            compose.onNodeWithText(title).performClick()
            val periods = listOf(
                R.string.accomplishments_day, R.string.accomplishments_week, R.string.accomplishments_month,
                R.string.accomplishments_year, R.string.accomplishments_all_time,
            )
            for (period in periods) {
                compose.onNode(hasText(app.getString(period)) and hasClickAction()).assertIsDisplayed().performClick().assertIsSelected()
            }
            compose.waitUntil(10_000) { compose.onAllNodesWithText(taskTitle).fetchSemanticsNodes().isNotEmpty() }
            compose.onNodeWithText(taskTitle).assertHasNoClickAction()
            assertEquals(listOf(id), repo.accomplishments(AccomplishmentPeriod.ALL_TIME, 0, 1u)?.tasks?.map { it.id })

            val completed = app.resources.getQuantityString(R.plurals.accomplishments_count, 1, 1)
            compose.onNode(hasContentDescription(completed, substring = true) and hasClickAction())
                .assertIsDisplayed().performClick().assertIsSelected()
            compose.onNodeWithText(app.getString(R.string.accomplishments_by_project)).performClick()
            val inboxSummary = app.getString(R.string.accomplishments_chart_value, app.getString(R.string.inbox), completed)
            compose.onNodeWithContentDescription(inboxSummary).assertIsDisplayed().performClick().assertIsSelected()

            val announcement = app.getString(R.string.accomplishments_celebration_announcement)
            compose.onNodeWithContentDescription(announcement).assertDoesNotExist()
            compose.mainClock.autoAdvance = false
            try {
                compose.onNodeWithText(app.getString(R.string.celebrate)).performClick()
                compose.mainClock.advanceTimeBy(100)
                compose.onNodeWithContentDescription(announcement).assertExists()
            } finally { compose.mainClock.autoAdvance = true }

            compose.runOnUiThread { vm.openSettingsDestination("tasks.accomplishments") }
            compose.onNodeWithContentDescription(title).performScrollTo().assertIsOn().performClick()
            compose.waitUntil(10_000) { vm.state.value.snapshot?.settings?.accomplishments == false }
            assertNull(repo.accomplishments(AccomplishmentPeriod.ALL_TIME, 0, 1u))
        } finally {
            mounted?.platform?.foreground(false)
            repo.close()
            repo.directory.deleteRecursively()
        }
    }
}
