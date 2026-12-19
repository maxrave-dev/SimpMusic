package com.maxrave.simpmusic.ui.icon

import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.PathFillType
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.StrokeJoin
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.graphics.vector.path
import androidx.compose.ui.unit.dp

@Suppress("CheckReturnValue")
val SimpIcons.BugReport: ImageVector
  get() {
    if (_BugReport != null) {
      return _BugReport!!
    }
    _BugReport =
      ImageVector.Builder(
          name = "BugReport",
          defaultWidth = 24.dp,
          defaultHeight = 24.dp,
          viewportWidth = 24f,
          viewportHeight = 24f,
        )
        .apply {
          path(
            fill = SolidColor(Color.Black),
            fillAlpha = 1f,
            stroke = null,
            strokeAlpha = 1f,
            strokeLineWidth = 1f,
            strokeLineCap = StrokeCap.Butt,
            strokeLineJoin = StrokeJoin.Bevel,
            strokeLineMiter = 1f,
            pathFillType = PathFillType.Companion.NonZero,
          ) {
            moveTo(12f, 21f)
            quadTo(10.38f, 21f, 8.99f, 20.2f)
            reflectiveQuadTo(6.8f, 18f)
            horizontalLineTo(5f)
            quadTo(4.58f, 18f, 4.29f, 17.71f)
            quadTo(4f, 17.43f, 4f, 17f)
            reflectiveQuadTo(4.29f, 16.29f)
            reflectiveQuadTo(5f, 16f)
            horizontalLineTo(6.1f)
            quadTo(6.03f, 15.5f, 6.01f, 15f)
            reflectiveQuadTo(6f, 14f)
            horizontalLineTo(5f)
            quadTo(4.58f, 14f, 4.29f, 13.71f)
            quadTo(4f, 13.43f, 4f, 13f)
            reflectiveQuadTo(4.29f, 12.29f)
            reflectiveQuadTo(5f, 12f)
            horizontalLineTo(6f)
            quadTo(6f, 11.5f, 6.01f, 11f)
            reflectiveQuadTo(6.1f, 10f)
            horizontalLineTo(5f)
            quadTo(4.58f, 10f, 4.29f, 9.71f)
            reflectiveQuadTo(4f, 9f)
            quadTo(4f, 8.57f, 4.29f, 8.29f)
            reflectiveQuadTo(5f, 8f)
            horizontalLineTo(6.8f)
            quadTo(7.15f, 7.43f, 7.59f, 6.93f)
            reflectiveQuadTo(8.6f, 6.05f)
            lineTo(7.68f, 5.1f)
            quadTo(7.4f, 4.82f, 7.4f, 4.41f)
            reflectiveQuadTo(7.7f, 3.7f)
            quadTo(7.98f, 3.42f, 8.4f, 3.42f)
            quadToRelative(0.43f, 0f, 0.7f, 0.28f)
            lineToRelative(1.45f, 1.45f)
            quadToRelative(0.7f, -0.22f, 1.43f, -0.22f)
            reflectiveQuadTo(13.4f, 5.15f)
            lineTo(14.9f, 3.67f)
            quadTo(15.18f, 3.4f, 15.59f, 3.4f)
            reflectiveQuadTo(16.3f, 3.7f)
            quadToRelative(0.27f, 0.27f, 0.27f, 0.7f)
            reflectiveQuadTo(16.3f, 5.1f)
            lineTo(15.35f, 6.05f)
            quadToRelative(0.57f, 0.38f, 1.04f, 0.86f)
            reflectiveQuadTo(17.2f, 8f)
            horizontalLineTo(19f)
            quadToRelative(0.43f, 0f, 0.71f, 0.29f)
            reflectiveQuadTo(20f, 9f)
            quadToRelative(0f, 0.42f, -0.29f, 0.71f)
            reflectiveQuadTo(19f, 10f)
            horizontalLineTo(17.9f)
            quadToRelative(0.07f, 0.5f, 0.09f, 1f)
            reflectiveQuadTo(18f, 12f)
            horizontalLineToRelative(1f)
            quadToRelative(0.43f, 0f, 0.71f, 0.29f)
            reflectiveQuadTo(20f, 13f)
            reflectiveQuadToRelative(-0.29f, 0.71f)
            reflectiveQuadTo(19f, 14f)
            horizontalLineTo(18f)
            quadToRelative(0f, 0.5f, -0.01f, 1f)
            reflectiveQuadTo(17.9f, 16f)
            horizontalLineTo(19f)
            quadToRelative(0.43f, 0f, 0.71f, 0.29f)
            reflectiveQuadTo(20f, 17f)
            reflectiveQuadToRelative(-0.29f, 0.71f)
            reflectiveQuadTo(19f, 18f)
            horizontalLineTo(17.2f)
            quadToRelative(-0.8f, 1.4f, -2.19f, 2.2f)
            reflectiveQuadTo(12f, 21f)
            close()
            moveTo(11f, 16f)
            horizontalLineToRelative(2f)
            quadToRelative(0.43f, 0f, 0.71f, -0.29f)
            reflectiveQuadTo(14f, 15f)
            reflectiveQuadTo(13.71f, 14.29f)
            reflectiveQuadTo(13f, 14f)
            horizontalLineTo(11f)
            quadToRelative(-0.42f, 0f, -0.71f, 0.29f)
            reflectiveQuadTo(10f, 15f)
            reflectiveQuadToRelative(0.29f, 0.71f)
            reflectiveQuadTo(11f, 16f)
            close()
            moveToRelative(0f, -4f)
            horizontalLineToRelative(2f)
            quadToRelative(0.43f, 0f, 0.71f, -0.29f)
            quadTo(14f, 11.43f, 14f, 11f)
            reflectiveQuadTo(13.71f, 10.29f)
            reflectiveQuadTo(13f, 10f)
            horizontalLineTo(11f)
            quadToRelative(-0.42f, 0f, -0.71f, 0.29f)
            reflectiveQuadTo(10f, 11f)
            reflectiveQuadToRelative(0.29f, 0.71f)
            reflectiveQuadTo(11f, 12f)
            close()
          }
        }
        .buildSimpIcon()
    return _BugReport!!
  }

private var _BugReport: ImageVector? = null
