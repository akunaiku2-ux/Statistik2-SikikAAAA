package id.statforge.common

import java.io.FileNotFoundException
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Test

class EngineFailureMapperTest {
    @Test
    fun mapsLocalizedMessageAndSuggestedActionButNeverTechnicalDetails() {
        val failure = EngineFailureMapper.map(
            fixture("engine-error-with-private-details.json"),
            "id-ID",
        )
        assertEquals("E_ZERO_VARIANCE", failure.code)
        assertEquals("Variabel tidak bervariasi.", failure.message)
        assertEquals("drop_zero_variance_column", failure.actions.single().id)
        assertEquals("Hapus variabel", failure.actions.single().label)
        assertFalse(failure.message.contains("private stack trace"))
        assertFalse(failure.actions.toString().contains("private stack trace"))
    }

    @Test
    fun malformedErrorsBecomeSafeGenericMessages() {
        val failure = EngineFailureMapper.map("panic: private", "en-US")
        assertEquals("E_INTERNAL", failure.code)
        assertEquals("The analysis could not be completed. Review your selections and try again.", failure.message)
    }

    @Test
    fun acceptsLocalizedResourceFallbackForUnknownFailures() {
        val failure = EngineFailureMapper.map(
            "{\"code\":\"E_INTERNAL\",\"message_en\":\" \"}",
            "en-US",
            fallbackMessage = "Resource-backed fallback.",
        )

        assertEquals("Resource-backed fallback.", failure.message)
    }

    @Test
    fun skipsMalformedSuggestedActionsAndFallsBackFromBlankMessages() {
        val failure = EngineFailureMapper.map(
            """{"code":"E_INTERNAL","message_en":"","suggested_actions":[{"label_en":"Broken action"}]}""",
            "en-US",
        )

        assertEquals("The analysis could not be completed. Review your selections and try again.", failure.message)
        assertEquals(emptyList<FailureAction>(), failure.actions)
    }

    private fun fixture(name: String): String =
        javaClass.getResource("/$name")?.readText()
            ?: throw FileNotFoundException("Missing fixture: $name")
}
