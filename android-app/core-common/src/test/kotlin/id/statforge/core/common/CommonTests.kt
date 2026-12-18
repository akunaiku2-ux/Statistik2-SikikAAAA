package id.statforge.core.common

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class ApaNumbersTest {

    @Test
    fun `p value gaya APA tanpa nol di depan`() {
        assertEquals(".023", ApaNumbers.pValue(0.023))
        assertEquals("< .001", ApaNumbers.pValue(0.0004))
        assertEquals("> .999", ApaNumbers.pValue(0.9995))
        assertEquals(".500", ApaNumbers.pValue(0.5))
    }

    @Test
    fun `angka NaN dan Infinity aman`() {
        assertEquals(ApaNumbers.MISSING, ApaNumbers.pValue(null))
        assertEquals(ApaNumbers.MISSING, ApaNumbers.decimal(Double.NaN))
        assertEquals(ApaNumbers.MISSING, ApaNumbers.correlation(Double.POSITIVE_INFINITY))
    }

    @Test
    fun `decimal dua tempat gaya US`() {
        assertEquals("2.35", ApaNumbers.decimal(2.3456))
        assertEquals("12.00", ApaNumbers.decimal(12.0))
        assertEquals("2.3456", ApaNumbers.decimal(2.3456, 4))
    }

    @Test
    fun `korelasi tanpa nol di depan dengan tanda minus tipografis`() {
        assertEquals(".45", ApaNumbers.correlation(0.45))
        assertEquals("−.32", ApaNumbers.correlation(-0.321))
        assertEquals("1.00", ApaNumbers.correlation(-1.0).replace("−", ""))
    }

    @Test
    fun `sel tabel mengikuti format blok`() {
        assertEquals(".045", ApaNumbers.cell("0.045", format = "p", decimals = 3))
        assertEquals("2.35", ApaNumbers.cell("2.345", format = "num", decimals = 2))
        assertEquals("42", ApaNumbers.cell("42.9", format = "int", decimals = 0))
        assertEquals("SPSS", ApaNumbers.cell("SPSS", format = "text", decimals = 2))
        assertEquals(ApaNumbers.MISSING, ApaNumbers.cell(null, format = "num", decimals = 2))
    }
}

class ErrorHumanizerTest {

    private val envelope = id.statforge.engine.api.model.ErrorEnvelope(
        code = "E_TYPE_MISMATCH",
        message_id = "Tipe variabel tidak cocok untuk uji ini.",
        message_en = "Variable type does not match this test.",
        suggested_actions = listOf(
            id.statforge.engine.api.model.SuggestedAction(
                action_id = "make_dummies",
                label_id = "Buat variabel dummy otomatis?",
                label_en = "Create dummy variables?",
            ),
        ),
        technical = "panicked at internal — rahasia mesin",
    )

    @Test
    fun `pesan memakai bahasa Indonesia default`() {
        val human = ErrorHumanizer.humanize(envelope)
        assertEquals("Tipe variabel tidak cocok untuk uji ini.", human.message)
        assertEquals("Buat variabel dummy otomatis?", human.actions.first().label)
    }

    @Test
    fun `pesan memakai bahasa Inggris bila diminta`() {
        val human = ErrorHumanizer.humanize(envelope, language = "en")
        assertEquals("Variable type does not match this test.", human.message)
    }

    @Test
    fun `teks teknikal tidak pernah masuk pesan UI`() {
        val human = ErrorHumanizer.humanize(envelope)
        assertFalse(human.message.contains("panicked"))
        assertTrue(human.technical != null) // tetap tersedia untuk layar detail teknis tersembunyi
    }

    @Test
    fun `galat tak-bentuk tidak bocorkan teks mentah`() {
        val human = ErrorHumanizer.humanizeRaw("bukan json {{{")
        assertEquals("E_INTERNAL", human?.code)
        assertTrue(human?.message?.contains("{{") == false)
    }
}
