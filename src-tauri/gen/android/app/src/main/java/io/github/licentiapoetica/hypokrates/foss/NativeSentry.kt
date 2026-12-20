package io.github.licentiapoetica.hypokrates

import android.content.Context

object NativeSentry {
  @Suppress("UNUSED_PARAMETER")
  fun apply(context: Context, enabled: Boolean) = Unit

  @Suppress("UNUSED_PARAMETER")
  fun captureExit(exit: ProcessExit) = Unit
}
