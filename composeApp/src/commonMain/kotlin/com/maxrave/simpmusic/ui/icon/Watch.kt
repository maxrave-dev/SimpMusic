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
val SimpIcons.Watch: ImageVector
  get() {
    if (_Watch != null) {
      return _Watch!!
    }
    _Watch =
      ImageVector.Builder(
          name = "Watch",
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
            moveTo(10.5f, 22f)
            quadTo(9.85f, 22f, 9.31f, 21.61f)
            quadTo(8.78f, 21.23f, 8.58f, 20.58f)
            lineTo(8f, 18.65f)
            quadTo(7.85f, 18.15f, 7.54f, 17.64f)
            reflectiveQuadTo(6.73f, 16.58f)
            quadTo(5.88f, 15.65f, 5.44f, 14.48f)
            reflectiveQuadTo(5f, 12f)
            quadTo(5f, 10.73f, 5.44f, 9.55f)
            quadTo(5.88f, 8.38f, 6.73f, 7.43f)
            quadTo(7.23f, 6.85f, 7.54f, 6.35f)
            reflectiveQuadTo(8f, 5.35f)
            lineTo(8.58f, 3.42f)
            quadTo(8.78f, 2.77f, 9.31f, 2.39f)
            reflectiveQuadTo(10.5f, 2f)
            horizontalLineToRelative(3f)
            quadToRelative(0.65f, 0f, 1.19f, 0.39f)
            reflectiveQuadToRelative(0.74f, 1.04f)
            lineTo(16f, 5.35f)
            quadToRelative(0.15f, 0.5f, 0.46f, 1.01f)
            reflectiveQuadToRelative(0.81f, 1.06f)
            quadToRelative(0.85f, 0.92f, 1.29f, 2.1f)
            reflectiveQuadTo(19f, 12f)
            quadToRelative(0f, 1.27f, -0.44f, 2.45f)
            reflectiveQuadToRelative(-1.29f, 2.13f)
            quadToRelative(-0.5f, 0.57f, -0.81f, 1.07f)
            reflectiveQuadToRelative(-0.46f, 1f)
            lineToRelative(-0.57f, 1.93f)
            quadToRelative(-0.2f, 0.65f, -0.74f, 1.04f)
            reflectiveQuadTo(13.5f, 22f)
            horizontalLineToRelative(-3f)
            close()
            moveToRelative(5.04f, -6.46f)
            quadTo(17f, 14.08f, 17f, 12f)
            quadTo(17f, 9.92f, 15.54f, 8.46f)
            reflectiveQuadTo(12f, 7f)
            quadTo(9.93f, 7f, 8.46f, 8.46f)
            reflectiveQuadTo(7f, 12f)
            reflectiveQuadToRelative(1.46f, 3.54f)
            reflectiveQuadTo(12f, 17f)
            reflectiveQuadToRelative(3.54f, -1.46f)
            close()
          }
        }
        .buildSimpIcon()
    return _Watch!!
  }

private var _Watch: ImageVector? = null
