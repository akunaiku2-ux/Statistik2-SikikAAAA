package id.statforge.engine.api

import kotlinx.serialization.json.Json
import kotlinx.serialization.json.jsonObject
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

/**
 * Tes parser terhadap fixture bentuk JSON Charter A.7.3 (bentuk sama dengan yang
 * dipantulkan FakeEngineGateway di source set tes modul lain).
 */
class EngineJsonTest {

    @Test
    fun `parse DatasetInfo dengan field tambahan tetap berhasil`() {
        val raw = """
            {"dataset_id":"ds1","name":"Survei Likert (contoh)","n_rows":8,"n_cols":4,"revision":3,
             "can_undo":true,"can_redo":false,"filter_active":false,"weight_col":null,"split_cols":[],
             "columns":[{"index":0,"name":"id","dtype":"i64","measure":"scale","n_missing":0}],
             "field_masa_depan_yang_belum_dikenal":123}
        """.trimIndent()
        val info = EngineJson.parseDatasetInfo(raw)
        assertEquals("ds1", info.dataset_id)
        assertEquals(8L, info.n_rows)
        assertEquals(1, info.columns.size)
        assertEquals("i64", info.columns[0].dtype)
    }

    @Test
    fun `parse RowsWindow dengan sel hilang null`() {
        val raw = """
            {"dataset_id":"ds1","revision":3,"offset":0,"row_count":2,
             "columns":[
               {"index":0,"name":"id","values":[1,2]},
               {"index":1,"name":"skor","values":[4.5,null],"user_missing_flags":[false,false]}
             ]}
        """.trimIndent()
        val w = EngineJson.parseRowsWindow(raw)
        assertEquals(2, w.row_count)
        assertEquals(2, w.columns.size)
        assertTrue(w.columns[1].values[1].toString() == "null")
    }

    @Test
    fun `parse katalog dengan metode planned tetap muncul`() {
        val raw = """
            {"contract":"1.0","methods":[
              {"id":"general.ttest.independent","tier":"general","family":"ttest",
               "title_id":"Uji-t Independen","title_en":"Independent t-test",
               "status":"implemented","profiles_supported":["spss","stata"],
               "slots":[{"key":"dependent","label_id":"Variabel dependen","label_en":"Dependent variable",
                         "accepts":{"measures":["scale"],"dtypes":["f64"]},"min":1,"max":1,"required":true}],
               "options":[{"key":"var_equal","type":"bool","default":true,"advanced":false,
                           "label_id":"Varian dianggap sama","label_en":"Equal variances assumed"}],
               "supports_canvas":false},
              {"id":"sem.cb.cbsem_ml","tier":"sem","family":"cb","title_id":"CB-SEM (ML)",
               "title_en":"CB-SEM (ML)","status":"planned","supports_canvas":true}
            ]}
        """.trimIndent()
        val catalog = EngineJson.parseCatalog(raw)
        assertEquals(2, catalog.methods.size)
        assertTrue(catalog.methods[0].isImplemented)
        assertTrue(!catalog.methods[1].isImplemented)
        assertEquals("planned", catalog.methods[1].status)
        assertEquals(1, catalog.methods[0].slots.size)
        assertEquals("spss", catalog.methods[0].profiles_supported[0])
    }

    @Test
    fun `decodeBlocks mengabaikan blok type tak dikenal dengan anggun`() {
        val blocks = listOf(
            Json.parseToJsonElement(
                """{"type":"table","id":"t1","title":"Koefisien","columns":[],"rows":[],"notes":[]}""",
            ).jsonObject,
            Json.parseToJsonElement(
                """{"type":"blok_masa_depan","id":"f1","data_baru":{"x":1}}""",
            ).jsonObject,
        )
        val decoded = EngineJson.decodeBlocks(blocks)
        assertEquals(2, decoded.size)
        assertTrue(decoded[0] is id.statforge.engine.api.model.TableBlock)
        val unknown = decoded[1] as id.statforge.engine.api.model.UnknownBlock
        assertEquals("blok_masa_depan", unknown.original_type)
        assertEquals("f1", unknown.id)
    }

    @Test
    fun `parse error envelope manusiawi`() {
        val raw = """
            {"code":"E_TYPE_MISMATCH","message_id":"Tipe variabel tidak cocok","message_en":"Variable type mismatch",
             "suggested_actions":[{"action_id":"make_dummies","label_id":"Buat variabel dummy","label_en":"Make dummies","payload":{}}],
             "details":{},"technical":"panicked at internal (tidak boleh tampil di UI)"}
        """.trimIndent()
        val err = EngineJson.parseError(raw)
        assertEquals("E_TYPE_MISMATCH", err.code)
        assertEquals(1, err.suggested_actions.size)
        assertEquals("make_dummies", err.suggested_actions[0].action_id)
    }

    @Test
    fun `parse poll job dan validation report`() {
        val poll = EngineJson.parsePoll(
            """{"state":"running","progress":42,"stage":"bootstrap","result":null,"error":null}""",
        )
        assertEquals("running", poll.state)
        assertEquals(42, poll.progress)

        val validation = EngineJson.parseValidation(
            """{"ok":false,"issues":[{"severity":"warning","slot":"dependent","column":"skor",
                "code":"zero_variance","message_id":"Varians nol","message_en":"Zero variance","fix":null}]}""",
        )
        assertTrue(!validation.ok)
        assertEquals("warning", validation.issues[0].severity)
    }

    @Test
    fun `request bersambung ke JSON sesuai A7_3`() {
        val req = id.statforge.engine.api.model.AnalysisRequest(
            method_id = "general.ttest.independent",
            dataset_id = "ds1",
            profile = "spss",
            roles = mapOf("dependent" to listOf("skor"), "grouping" to listOf("gender")),
            seed = 42,
        )
        val raw = req.toJsonString()
        assertTrue("contract harus hadir (encodeDefaults=true)", raw.contains("\"contract\":\"1.0\""))
        assertTrue(raw.contains("\"method_id\":\"general.ttest.independent\""))
        val back = EngineJson.parseRequest(raw)
        assertEquals(42L, back.seed)
        assertEquals("spss", back.profile)
    }

    @Test
    fun `loader refleksi mengembalikan null tanpa bridge`() {
        assertNull(EngineGatewayLoader.load())
    }
}
