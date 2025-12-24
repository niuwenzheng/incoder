@file:Suppress("UNCHECKED_CAST", "USELESS_CAST", "INAPPLICABLE_JVM_NAME", "UNUSED_ANONYMOUS_PARAMETER", "NAME_SHADOWING", "UNNECESSARY_NOT_NULL_ASSERTION")
package uni.UNIuniappx
import io.dcloud.uniapp.*
import io.dcloud.uniapp.extapi.*
import io.dcloud.uniapp.framework.*
import io.dcloud.uniapp.runtime.*
import io.dcloud.uniapp.vue.*
import io.dcloud.uniapp.vue.shared.*
import io.dcloud.unicloud.*
import io.dcloud.uts.*
import io.dcloud.uts.Map
import io.dcloud.uts.Set
import io.dcloud.uts.UTSAndroid
import kotlin.properties.Delegates
import io.dcloud.uniapp.extapi.scanCode as uni_scanCode
import io.dcloud.uniapp.extapi.showModal as uni_showModal
open class GenPagesCoderIndex : BasePage {
    constructor(__ins: ComponentInternalInstance, __renderer: String?) : super(__ins, __renderer) {}
    companion object {
        @Suppress("UNUSED_PARAMETER", "UNUSED_VARIABLE")
        var setup: (__props: GenPagesCoderIndex) -> Any? = fun(__props): Any? {
            val __ins = getCurrentInstance()!!
            val _ctx = __ins.proxy as GenPagesCoderIndex
            val _cache = __ins.renderCache
            val title = ref("scanCode")
            val name = ref("")
            fun gen_nameValue_fn(e: UniInputEvent) {
                name.value = e.detail.value
            }
            val nameValue = ::gen_nameValue_fn
            fun gen_scan_fn(): UTSPromise<String> {
                return UTSPromise(fun(res, rej){
                    uni_scanCode(ScanCodeOptions(success = fun(data: ScanCodeSuccess){
                        res(data.result)
                    }
                    , fail = fun(err: ScanCodeFail){
                        rej(err)
                    }
                    ))
                }
                )
            }
            val scan = ::gen_scan_fn
            fun gen_doScan_fn(): UTSPromise<Unit> {
                return wrapUTSPromise(suspend {
                        val str = await(scan())
                        val list: UTSArray<String> = str.split(",")
                        val res = await(apiSendData(object : UTSJSONObject() {
                            var name = name.value
                            var code = list[2]
                            var data = str
                        }))
                        console.log("------ ", res.status, " at pages/coder/index.uvue:51")
                        if (res.status == "success") {
                            uni_showModal(ShowModalOptions(title = "是否继续？", success = fun(result: UniShowModalResult){
                                if (result.confirm) {
                                    gen_doScan_fn()
                                }
                            }))
                        } else {
                            uni_showModal(ShowModalOptions(title = "请求出错"))
                        }
                })
            }
            val doScan = ::gen_doScan_fn
            return fun(): Any? {
                val _component_page_head = resolveComponent("page-head")
                return _cE("view", null, _uA(
                    _cV(_component_page_head, _uM("title" to "录入")),
                    _cE("view", _uM("class" to "uni-padding-wrap uni-common-mt"), _uA(
                        _cE("view", _uM("class" to "scan-result"), _uA(
                            _cE("input", _uM("onInput" to nameValue, "value" to name.value, "placeholder" to "请输入姓名"), null, 40, _uA(
                                "value"
                            ))
                        )),
                        _cE("view", _uM("class" to "uni-btn-v"), _uA(
                            _cE("button", _uM("type" to "primary", "onClick" to doScan), "开始扫码")
                        ))
                    ))
                ))
            }
        }
        val styles: Map<String, Map<String, Map<String, Any>>> by lazy {
            _nCS(_uA(
                styles0
            ), _uA(
                GenApp.styles
            ))
        }
        val styles0: Map<String, Map<String, Map<String, Any>>>
            get() {
                return _uM("scan-result" to _pS(_uM("minHeight" to 25, "lineHeight" to "25px")))
            }
        var inheritAttrs = true
        var inject: Map<String, Map<String, Any?>> = _uM()
        var emits: Map<String, Any?> = _uM()
        var props = _nP(_uM())
        var propsNeedCastKeys: UTSArray<String> = _uA()
        var components: Map<String, CreateVueComponent> = _uM()
    }
}
