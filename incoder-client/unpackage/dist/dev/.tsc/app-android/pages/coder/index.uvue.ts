import { ref } from 'vue'
	import { apiSendData } from '../../api/index.uts'
	
	// 定义响应式数据
	
const __sfc__ = defineComponent({
  __name: 'index',
  setup(__props) {
const __ins = getCurrentInstance()!;
const _ctx = __ins.proxy as InstanceType<typeof __sfc__>;
const _cache = __ins.renderCache;

	const title = ref('scanCode')
	const name = ref("")

	function nameValue(e : UniInputEvent) {
		name.value = e.detail.value
	}

	function scan() : Promise<string> {
		return new Promise((res, rej) => {
			uni.scanCode({
				success: (data : ScanCodeSuccess) => {
					res(data.result)
				},
				fail: (err : ScanCodeFail) => {
					rej(err)
				}
			});
		})
	}

	// 定义扫码方法
	async function doScan() {

		// 逗号分割
		const str = await scan()
		const list : string[] = str.split(',')

		const res = await apiSendData({
			name: name.value,
			code: list[2],
			data: str
		})
		console.log('------ ', res.status, " at pages/coder/index.uvue:51");
		if (res.status == "success") {
			uni.showModal({
				title: '是否继续？',
				success: (result : UniShowModalResult) => {
					if (result.confirm) {
						doScan()
					}
				}
			})
		} else {
			uni.showModal({
				title: '请求出错',
			})
		}

	}

return (): any | null => {

const _component_page_head = resolveComponent("page-head")

  return _cE("view", null, [
    _cV(_component_page_head, _uM({ title: "录入" })),
    _cE("view", _uM({ class: "uni-padding-wrap uni-common-mt" }), [
      _cE("view", _uM({ class: "scan-result" }), [
        _cE("input", _uM({
          onInput: nameValue,
          value: name.value,
          placeholder: "请输入姓名"
        }), null, 40 /* PROPS, NEED_HYDRATION */, ["value"])
      ]),
      _cE("view", _uM({ class: "uni-btn-v" }), [
        _cE("button", _uM({
          type: "primary",
          onClick: doScan
        }), "开始扫码")
      ])
    ])
  ])
}
}

})
export default __sfc__
const GenPagesCoderIndexStyles = [_uM([["scan-result", _pS(_uM([["minHeight", 25], ["lineHeight", "25px"]]))]])]
