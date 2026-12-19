package id.statforge.common

import android.content.Context
import android.content.res.Configuration
import android.os.LocaleList

/** Reads a string through Android's `values`/`values-in` resource selection for an explicit locale. */
fun Context.localizedString(resourceId: Int, languageTag: String? = null, vararg formatArgs: Any): String {
    val localizedContext = languageTag
        ?.takeIf { it.isNotBlank() }
        ?.let { tag ->
            val configuration = Configuration(resources.configuration)
            configuration.setLocales(LocaleList.forLanguageTags(tag))
            createConfigurationContext(configuration)
        }
    val localizedResources = localizedContext?.resources ?: resources

    return if (formatArgs.isEmpty()) {
        localizedResources.getString(resourceId)
    } else {
        localizedResources.getString(resourceId, *formatArgs)
    }
}

/** Resolves bridge errors with localized app-owned fallback copy and never exposes diagnostics. */
fun Context.mapEngineFailure(errorJson: String, languageTag: String): HumanFailure =
    EngineFailureMapper.map(
        errorJson = errorJson,
        languageTag = languageTag,
        fallbackMessage = localizedString(R.string.engine_failure_generic, languageTag),
    )
