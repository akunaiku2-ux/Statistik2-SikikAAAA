package id.statforge.common

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Test

class EngineFailureMapperTest {
    @Test
    fun mapsLocalizedMessageAndSuggestedActionButNeverTechnicalDetails() {
        val failure = EngineFailureMapper.map(
            """{"code":"E_ZERO_VARIANCE","message_id":"Variabel tidak bervariasi.","message_en":"Variable has no variance.","technical":"private stack trace","suggested_actions":[{"action_id":"drop_zero_variance_column","label_id":"Hapus variabel","label_en":"Drop variable","payload":{"column":"x"}}]}""",
            "id-ID",
        )
        assertEquals("E_ZERO_VARIANCE", failure.code)
        assertEquals("Variabel tidak bervariasi.", failure.message)
        assertEquals("Hapus variabel", failure.actions.single().label)
        assertFalse(failure.message.contains("private stack trace"))
    }

    @Test
    fun malformedErrorsBecomeSafeGenericMessages() {
        val failure = EngineFailureMapper.map("panic: private", "en-US")
        assertEquals("E_INTERNAL", failure.code)
        assertEquals("The analysis could not be completed. Review your selections and try again.", failure.message)
    }
}
