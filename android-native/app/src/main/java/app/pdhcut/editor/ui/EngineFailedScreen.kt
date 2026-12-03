// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah

package app.pdhcut.editor.ui

import androidx.compose.foundation.background
import app.pdhcut.editor.R
import androidx.compose.ui.res.stringResource
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawingPadding
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import app.pdhcut.editor.ui.theme.PdhCutColors
import app.pdhcut.editor.ui.theme.PdhCutType
import app.pdhcut.editor.ui.theme.Spacing

/**
 * What a release build shows when its engine will not start: the reason,
 * and nothing to edit with, since without the engine nothing would be kept.
 */
@Composable
fun EngineFailedScreen(failure: Throwable) {
    Column(
        modifier = Modifier
            .fillMaxSize()
            .background(PdhCutColors.page)
            .safeDrawingPadding()
            .padding(Spacing.xl),
        verticalArrangement = Arrangement.spacedBy(Spacing.md),
    ) {
        Text(stringResource(R.string.phoneEngineFailed_title), style = PdhCutType.display, color = PdhCutColors.fg)
        Text(
            failure.message ?: failure.javaClass.simpleName,
            style = PdhCutType.body,
            color = PdhCutColors.fgMuted,
        )
        Text(
            stringResource(R.string.phoneEngineFailed_body),
            style = PdhCutType.body,
            color = PdhCutColors.fgMuted,
        )
    }
}
