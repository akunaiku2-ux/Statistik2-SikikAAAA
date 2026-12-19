package id.statforge.common

import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

class EngineCatalogTest {
    @Test
    fun parsesV1MethodsAndIgnoresUnknownFields() {
        val methods = EngineCatalog.methods(
            """{"contract":"1.0","methods":[{"id":"general.descriptives.summary","tier":"general","family":"descriptives","title_id":"Statistik deskriptif","title_en":"Descriptive statistics","description_id":"Ringkasan","description_en":"Summary","status":"implemented","slots":[{"key":"dependent","label_id":"Terikat","label_en":"Dependent","min":1,"max":1}],"future_field":true},{"id":"general.reg.ols","tier":"general","family":"regression","title_id":"Regresi","title_en":"Regression","description_id":"Rencana","description_en":"Planned","status":"planned"}]}""",
            "id-ID",
        )
        assertEquals(2, methods.size)
        assertEquals("Statistik deskriptif", methods.first().title)
        assertEquals(MethodStatus.IMPLEMENTED, methods.first().status)
        assertEquals(listOf(MethodSlot("dependent", "Terikat", 1, 1)), methods.first().slots)
        assertEquals(MethodStatus.PLANNED, methods.last().status)
    }

    @Test
    fun parsesSampleDatasetArrayShapeAndSuitability() {
        val datasets = EngineCatalog.sampleDatasets(
            """[{"id":"sample.survey_likert_pls","title_id":"Survei Likert","title_en":"Likert survey","description_id":"Contoh survei","description_en":"Survey sample","suitable_for":["sem.pls.pls_sem"],"future_field":"ignored"}]""",
            "id",
        )
        assertEquals(1, datasets.size)
        assertEquals("Survei Likert", datasets.single().title)
        assertEquals(listOf("sem.pls.pls_sem"), datasets.single().suitableFor)
    }

    @Test
    fun malformedCatalogDoesNotCrashTheUi() {
        assertTrue(EngineCatalog.methods("not-json", "en").isEmpty())
    }
}
