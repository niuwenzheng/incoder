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
open class GenComponentsServer : VueComponent {
    constructor(__ins: ComponentInternalInstance) : super(__ins) {}
    companion object {
        @Suppress("UNUSED_PARAMETER", "UNUSED_VARIABLE")
        var setup: (__props: GenComponentsServer) -> Any? = fun(__props): Any? {
            val __ins = getCurrentInstance()!!
            val _ctx = __ins.proxy as GenComponentsServer
            val _cache = __ins.renderCache
            val serverHost = ref("")
            fun gen_scan_fn() {
                uni_scanCode(ScanCodeOptions(success = fun(res: ScanCodeSuccess){
                    console.log("res: ", res, " at components/server.uvue:28")
                    serverHost.value = res.result
                    setServerHost(serverHost.value)
                }
                , fail = fun(err: ScanCodeFail){
                    console.log("err: ", err, " at components/server.uvue:33")
                }
                ))
            }
            val scan = ::gen_scan_fn
            fun gen_init_fn(): UTSPromise<Unit> {
                return wrapUTSPromise(suspend {
                        serverHost.value = await(getServerHost())
                })
            }
            val init = ::gen_init_fn
            init()
            return fun(): Any? {
                val _component_p = resolveComponent("p")
                return _cE("view", null, _uA(
                    _cE("view", null, _uA(
                        _cE("view", null, _uA(
                            _cV(_component_p, null, _uM("default" to withSlotCtx(fun(): UTSArray<Any> {
                                return _uA(
                                    _tD(serverHost.value)
                                )
                            }
                            ), "_" to 1)),
                            if (isTrue(serverHost.value)) {
                                _cE("button", _uM("key" to 0, "onClick" to scan), "重置")
                            } else {
                                _cC("v-if", true)
                            }
                        ))
                    )),
                    if (serverHost.value === "") {
                        _cE("view", _uM("key" to 0, "class" to "uni-padding-wrap uni-common-mt"), _uA(
                            _cE("view", _uM("class" to "uni-btn-v"), _uA(
                                _cE("button", _uM("type" to "primary", "onClick" to scan), "扫桌面软件二维码")
                            ))
                        ))
                    } else {
                        _cC("v-if", true)
                    }
                ))
            }
        }
        val styles: Map<String, Map<String, Map<String, Any>>> by lazy {
            _nCS(_uA(
                styles0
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
