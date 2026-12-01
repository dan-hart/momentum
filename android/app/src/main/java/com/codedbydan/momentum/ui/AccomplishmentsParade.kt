// SPDX-License-Identifier: GPL-3.0-or-later
package com.codedbydan.momentum.ui

import android.animation.ValueAnimator
import androidx.compose.animation.core.Animatable
import androidx.compose.animation.core.LinearEasing
import androidx.compose.animation.core.tween
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.runtime.*
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.drawscope.rotate
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.IntOffset
import androidx.compose.ui.unit.dp
import androidx.lifecycle.Lifecycle
import androidx.lifecycle.LifecycleEventObserver
import androidx.lifecycle.compose.LocalLifecycleOwner
import com.codedbydan.momentum.R
import kotlinx.coroutines.delay
import kotlin.math.roundToInt
import kotlin.math.sin

/** A silent, in-window parade. Decorative layers leave the chart and controls usable. */
@Composable internal fun AccomplishmentsParade(replay: Long, modifier: Modifier = Modifier) {
    val progress = remember { Animatable(0f) }
    var visible by remember { mutableStateOf(false) }
    var reducedMotion by remember { mutableStateOf(false) }
    val lifecycle = LocalLifecycleOwner.current.lifecycle
    DisposableEffect(lifecycle) {
        val observer = LifecycleEventObserver { _, event ->
            if (event == Lifecycle.Event.ON_STOP) visible = false
        }
        lifecycle.addObserver(observer)
        onDispose { lifecycle.removeObserver(observer) }
    }
    LaunchedEffect(replay) {
        if (replay == 0L) return@LaunchedEffect
        reducedMotion = !ValueAnimator.areAnimatorsEnabled()
        progress.snapTo(0f)
        visible = lifecycle.currentState.isAtLeast(Lifecycle.State.STARTED)
        if (!visible) return@LaunchedEffect
        if (reducedMotion) delay(2_400) else progress.animateTo(1f, tween(4_000, easing = LinearEasing))
        visible = false
    }
    val announcement = if (visible) stringResource(R.string.accomplishments_celebration_announcement) else ""
    Box(Modifier.size(1.dp).semantics {
        if (visible) contentDescription = announcement
        liveRegion = LiveRegionMode.Polite
    })
    if (!visible) return
    val scheme = MaterialTheme.colorScheme
    val colors = listOf(scheme.primary, scheme.secondary, scheme.tertiary, scheme.onSurface, scheme.primaryContainer)
    BoxWithConstraints(modifier.clearAndSetSemantics {}, contentAlignment = Alignment.CenterStart) {
        val bandWidth = minOf(264.dp, maxWidth - 20.dp).coerceAtLeast(0.dp)
        val widthPx = with(LocalDensity.current) { maxWidth.roundToPx() }
        val bandPx = with(LocalDensity.current) { bandWidth.roundToPx() }
        Canvas(Modifier.matchParentSize()) {
            val phase = if (reducedMotion) .48f else progress.value
            val alpha = if (reducedMotion) .92f else ((1f - phase) * 3f).coerceIn(0f, .92f)
            repeat(64) { index ->
                val spread = (index * 73 % 97) / 97f
                val x = size.width * (spread * .82f + phase * .18f)
                val fall = (index * 57 % 103) / 103f
                val y = size.height * (fall * .85f + phase * .14f)
                val particle = Offset(x, y)
                val color = colors[index % colors.size].copy(alpha = alpha)
                if (index % 3 == 0) drawCircle(color, 3.dp.toPx(), particle)
                else {
                    val twist = if (reducedMotion) 0f else phase * 210f
                    rotate(index * 29f + twist, particle) {
                        drawRect(color, particle - Offset(2.dp.toPx(), 5.dp.toPx()), Size(4.dp.toPx(), 10.dp.toPx()))
                    }
                }
            }
        }
        Surface(
            Modifier.offset {
                val x = if (reducedMotion) (widthPx - bandPx) / 2
                    else ((widthPx + bandPx) * progress.value).roundToInt() - bandPx
                IntOffset(x, -26.dp.roundToPx())
            }.width(bandWidth),
            shape = RoundedCornerShape(28.dp), color = scheme.primaryContainer,
            contentColor = scheme.onPrimaryContainer, shadowElevation = 8.dp,
        ) {
            val instruments = listOf(R.drawable.ic_parade_flag, R.drawable.ic_parade_horn, R.drawable.ic_parade_drum, R.drawable.ic_parade_note)
            Row(
                Modifier.fillMaxWidth().padding(horizontal = 8.dp, vertical = 10.dp),
                horizontalArrangement = Arrangement.SpaceEvenly,
                verticalAlignment = Alignment.CenterVertically,
            ) {
                instruments.forEachIndexed { index, instrument ->
                    Box(
                        Modifier.size(44.dp, 45.dp).offset {
                            val bounce = if (reducedMotion) 0f else sin(progress.value * 78f + index * 1.6f) * 4f
                            IntOffset(0, bounce.dp.roundToPx())
                        },
                    ) {
                        Icon(painterResource(R.drawable.ic_parade_march), null,
                            Modifier.align(Alignment.BottomStart).size(33.dp), tint = scheme.onPrimaryContainer)
                        Icon(painterResource(instrument), null,
                            Modifier.align(Alignment.TopEnd).offset(y = 5.dp).size(23.dp),
                            tint = scheme.onPrimaryContainer)
                    }
                }
            }
        }
    }
}
