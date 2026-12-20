package __PACKAGE__

import android.content.Intent
import android.net.Uri
import android.os.Build
import android.os.Bundle
import android.os.Environment
import android.provider.Settings

// Replaces the generated MainActivity (scripts/patch-android.py). It does one extra thing:
// worlds are written to Download/Arnis, which Android only lets an app do after the user has
// granted "All files access" (Android 11+) or the storage permission (Android 10 and older).
// Without it Arnis still works, but saves into its own folder, which file managers cannot open.
class MainActivity : TauriActivity() {
  override fun onCreate(savedInstanceState: Bundle?) {
    super.onCreate(savedInstanceState)
    askForStorageAccess()
  }


  private fun askForStorageAccess() {
    try {
      if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) {
        if (!Environment.isExternalStorageManager()) {
          val intent = Intent(Settings.ACTION_MANAGE_APP_ALL_FILES_ACCESS_PERMISSION)
          intent.data = Uri.parse("package:" + packageName)
          startActivity(intent)
        }
      } else {
        requestPermissions(
          arrayOf(
            "android.permission.READ_EXTERNAL_STORAGE",
            "android.permission.WRITE_EXTERNAL_STORAGE"
          ),
          1
        )
      }
    } catch (e: Exception) {
      // No settings screen to open on this device: the app saves to its own folder instead.
    }
  }
}
