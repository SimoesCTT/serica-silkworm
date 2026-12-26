package com.simoesctt.serica

import android.app.Activity
import android.content.Context
import android.content.Intent
import android.graphics.Canvas
import android.graphics.Color
import android.graphics.Paint
import android.net.Uri
import android.os.Bundle
import android.view.View
import android.widget.*
import java.io.File
import java.text.SimpleDateFormat
import java.util.*

object RustCore {
    init { System.loadLibrary("serica_core") }
    external fun nativeAnalyze(args: String): String
    external fun nativeVerifyPro(code: String, month: String): String
    external fun nativeVersion(): String
}

object SericaRules {
    const val FREE_BATCH_LIMIT = 1
    const val PRO_PRICE_USD_MONTH = 9
    const val SUPPORT_EMAIL = "amexsimoes@gmail.com"
    const val STRIPE_PRO_URL = "STRIPE_PRO_URL_PLACEHOLDER"
    const val PAYHIP_URL = "PAYHIP_URL_PLACEHOLDER"
    fun canAddBatch(count: Int, pro: Boolean) = pro || count < FREE_BATCH_LIMIT
    fun stageName(n: Int) = when (n) {
        1 -> "Instar I"; 2 -> "Instar II"; 3 -> "Instar III"; 4 -> "Instar IV"
        6 -> "Spinning / mounting"; else -> "Instar V"
    }
}

/** Tiny offline history chart: temperature (gold) and RH (green), auto-scaled. */
class ChartView(ctx: Context) : View(ctx) {
    var temps: List<Float> = emptyList(); var rhs: List<Float> = emptyList()
    private val gold = Paint().apply { color = Color.rgb(212,175,55); strokeWidth = 4f; isAntiAlias = true }
    private val green = Paint().apply { color = Color.rgb(120,200,120); strokeWidth = 4f; isAntiAlias = true }
    private val grid = Paint().apply { color = Color.rgb(70,70,70); strokeWidth = 1f }
    override fun onDraw(c: Canvas) {
        super.onDraw(c); c.drawColor(Color.rgb(18,18,22))
        for (i in 1..3) c.drawLine(0f, height*i/4f, width.toFloat(), height*i/4f, grid)
        fun line(v: List<Float>, p: Paint) {
            if (v.size < 2) return
            val lo = v.min(); val hi = v.max(); val span = if (hi-lo < 0.1f) 1f else hi-lo
            for (i in 1 until v.size) {
                val x1 = width*(i-1).toFloat()/(v.size-1); val x2 = width*i.toFloat()/(v.size-1)
                val y1 = height - (v[i-1]-lo)/span*(height-24f) - 12f
                val y2 = height - (v[i]-lo)/span*(height-24f) - 12f
                c.drawLine(x1,y1,x2,y2,p)
            }
        }
        line(temps,gold); line(rhs,green)
    }
}

class MainActivity : Activity() {
    private lateinit var stageSpinner: Spinner
    private lateinit var batchSpinner: Spinner
    private val fields = mutableMapOf<String,EditText>()
    private lateinit var output: TextView
    private lateinit var chart: ChartView
    private lateinit var proLabel: TextView
    private val prefs by lazy { getSharedPreferences("serica", MODE_PRIVATE) }
    private val pro: Boolean get() = prefs.getString("proMonth","") ==
        SimpleDateFormat("yyyyMM", Locale.US).format(Date())

    private fun batches(): MutableList<String> =
        (prefs.getString("batches","Batch 1") ?: "Batch 1").split("|").toMutableList()
    private fun historyFile(batch: String) = File(filesDir, "history_${batch.replace(Regex("[^A-Za-z0-9]"),"_")}.csv")

    override fun onCreate(saved: Bundle?) {
        super.onCreate(saved)
        val root = ScrollView(this)
        val col = LinearLayout(this).apply { orientation = LinearLayout.VERTICAL; setPadding(36,36,36,36)
            setBackgroundColor(Color.rgb(14,14,18)) }
        root.addView(col)
        fun text(s: String, size: Float, color: Int = Color.rgb(238,230,210)) = TextView(this).apply {
            text = s; textSize = size; setTextColor(color); setPadding(0,10,0,6) }
        col.addView(text("SERICA", 34f, Color.rgb(212,175,55)))
        col.addView(text("Silkworm sericulture monitor — instar-aware climate, disease-risk indices, " +
            "feeding plan and cocoon-yield forecast. Fully offline; readings never leave this phone.", 15f))
        proLabel = text("", 14f, Color.rgb(212,175,55)); col.addView(proLabel)

        col.addView(text("Batch", 14f))
        batchSpinner = Spinner(this); col.addView(batchSpinner)
        refreshBatches()
        val addBatch = Button(this).apply { text = "Add batch" }
        addBatch.setOnClickListener {
            val list = batches()
            if (!SericaRules.canAddBatch(list.size, pro)) {
                toast("Free plan: 1 batch. Serica Pro US\$9/month unlocks unlimited batches, full history and export.")
                return@setOnClickListener
            }
            list.add("Batch ${list.size+1}")
            prefs.edit().putString("batches", list.joinToString("|")).apply(); refreshBatches()
        }
        col.addView(addBatch)

        col.addView(text("Stage", 14f))
        stageSpinner = Spinner(this).apply {
            adapter = ArrayAdapter(this@MainActivity, android.R.layout.simple_spinner_dropdown_item,
                (1..6).map { SericaRules.stageName(it) })
            setSelection(4)
        }
        col.addView(stageSpinner)

        fun field(key: String, label: String, hint: String) {
            col.addView(text(label, 14f))
            val e = EditText(this).apply { this.hint = hint; setTextColor(Color.WHITE)
                setHintTextColor(Color.GRAY); inputType = android.text.InputType.TYPE_CLASS_NUMBER or
                android.text.InputType.TYPE_NUMBER_FLAG_DECIMAL }
            fields[key] = e; col.addView(e)
        }
        field("temp","Temperature °C","e.g. 24.5"); field("rh","Relative humidity %","e.g. 72")
        field("co2","CO₂ ppm (optional)","e.g. 900"); field("nh3","Ammonia ppm (optional)","e.g. 4")
        field("leaf","Leaf moisture % (optional)","e.g. 72"); field("lux","Light lux (optional)","e.g. 200")
        field("larvae","Larvae in batch","20000"); field("price","Cocoon price per kg","8")
        fields["larvae"]!!.setText("20000"); fields["price"]!!.setText("8")

        val analyze = Button(this).apply { text = "Analyze & save reading" }
        analyze.setOnClickListener { analyze() }; col.addView(analyze)

        chart = ChartView(this); chart.layoutParams = LinearLayout.LayoutParams(-1, 360); col.addView(chart)
        col.addView(text("History: temperature (gold) · humidity (green)", 12f, Color.GRAY))
        output = text("", 15f); col.addView(output)

        val export = Button(this).apply { text = "Share history CSV (Pro)" }
        export.setOnClickListener {
            if (!pro) { toast("Export is a Pro feature. Serica Pro US\$9/month."); return@setOnClickListener }
            val f = historyFile(currentBatch())
            if (!f.exists()) { toast("No readings yet."); return@setOnClickListener }
            val intent = Intent(Intent.ACTION_SEND).apply { type = "text/csv"
                putExtra(Intent.EXTRA_TEXT, f.readText()); putExtra(Intent.EXTRA_SUBJECT, "Serica ${currentBatch()} readings") }
            startActivity(Intent.createChooser(intent, "Share readings"))
        }
        col.addView(export)

        col.addView(text("Serica Pro — US\$9/month: unlimited batches, full history, CSV export, actuator plan. " +
            "Subscribe, then paste the unlock code emailed to you.", 14f))
        val buy = Button(this).apply { text = "Subscribe to Serica Pro" }
        buy.setOnClickListener {
            val url = SericaRules.STRIPE_PRO_URL
            if (url.startsWith("http")) startActivity(Intent(Intent.ACTION_VIEW, Uri.parse(url)))
            else toast("Email ${SericaRules.SUPPORT_EMAIL} to subscribe; your unlock code arrives by email.")
        }
        col.addView(buy)
        val code = EditText(this).apply { hint = "Unlock code"; setTextColor(Color.WHITE); setHintTextColor(Color.GRAY) }
        col.addView(code)
        val unlock = Button(this).apply { text = "Unlock Pro" }
        unlock.setOnClickListener {
            val month = SimpleDateFormat("yyyyMM", Locale.US).format(Date())
            if (RustCore.nativeVerifyPro(code.text.toString(), month) == "OK") {
                prefs.edit().putString("proMonth", month).apply(); toast("Pro unlocked for this month."); refreshPro()
            } else toast("Invalid or expired code.")
        }
        col.addView(unlock)
        col.addView(text("Environmental guidance only — Serica does not diagnose disease. " +
            "Pebrine/flacherie confirmation needs microscopic examination. " + RustCore.nativeVersion(), 12f, Color.GRAY))
        setContentView(root); refreshPro(); loadChart()
    }

    private fun currentBatch() = batchSpinner.selectedItem?.toString() ?: "Batch 1"
    private fun refreshBatches() {
        batchSpinner.adapter = ArrayAdapter(this, android.R.layout.simple_spinner_dropdown_item, batches())
    }
    private fun refreshPro() { proLabel.text = if (pro) "SERICA PRO active" else "Free plan — 1 batch" }
    private fun toast(s: String) = Toast.makeText(this, s, Toast.LENGTH_LONG).show()

    private fun analyze() {
        fun v(k: String) = fields[k]!!.text.toString().trim()
        if (v("temp").isEmpty() || v("rh").isEmpty()) { toast("Enter temperature and humidity."); return }
        val stage = stageSpinner.selectedItemPosition + 1
        val args = listOf(stage.toString(), v("temp"), v("rh"), v("co2"), v("nh3"), v("leaf"), v("lux"),
            v("larvae").ifEmpty{"20000"}, v("price").ifEmpty{"8"}).joinToString(",")
        output.text = RustCore.nativeAnalyze(args)
        val f = historyFile(currentBatch())
        if (!f.exists()) f.writeText("temp_c,rh,co2_ppm,ammonia_ppm,leaf_moisture_pct,light_lux\n")
        f.appendText("${v("temp")},${v("rh")},${v("co2")},${v("nh3")},${v("leaf")},${v("lux")}\n")
        if (!pro) { // free: keep last 7 days of hourly-ish readings (168 rows)
            val lines = f.readLines(); if (lines.size > 169)
                f.writeText((listOf(lines[0]) + lines.takeLast(168)).joinToString("\n") + "\n")
        }
        loadChart()
    }
    private fun loadChart() {
        val f = historyFile(currentBatch()); if (!f.exists()) return
        val rows = f.readLines().drop(1).mapNotNull { it.split(",").let { c ->
            val t = c.getOrNull(0)?.toFloatOrNull(); val r = c.getOrNull(1)?.toFloatOrNull()
            if (t != null && r != null) t to r else null } }
        chart.temps = rows.map { it.first }; chart.rhs = rows.map { it.second }; chart.invalidate()
    }
}
