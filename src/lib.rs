use serde::Serialize;
use swc_core::base::config::Options;
use swc_core::binding_macros::wasm;
use swc_core::binding_macros::wasm::compiler;
use swc_core::ecma::parser::{lexer::Lexer, Parser, StringInput};
use wasm_bindgen::prelude::*;

#[wasm_bindgen(js_name = "debugTransform")]
pub fn debug_transform_direct() -> JsValue {
    let c = compiler();
    wasm::try_with_handler_globals(c.cm.clone(), Default::default(), |handler| {
        c.run(|| {
            let fm = c.cm.new_source_file(
                wasm::FileName::Real("test.tsx".into()).into(),
                "const foo = {
                              XAM_CUSTOMER_AD_FUNNEL_NAV_ITEM_VIDEO: '',
                              XAM_MANAGEMENT_REQUEST_HEADLINE: '<b>{agency_name}</b> souhaite publier des annonces XING en votre nom.',
                              };",
            );

            let lexer = Lexer::new(Default::default(), Default::default(), StringInput::from(&*fm), None);
            let mut parser = Parser::new_from(lexer);
            let program = parser.parse_program().unwrap();

            // web_sys::console::log_1(&"=== DIRECT SWC DEBUG ===".into());
            // web_sys::console::log_2(&"Input:".into(), &fm.src.as_str().into());

            let result = c.process_js(handler, program, &Options::default()).unwrap();
            // web_sys::console::log_2(&"Direct SWC output:".into(), &result.code.clone().into());

            Ok(result.serialize(wasm::compat_serializer().as_ref()).unwrap())
        })
    }).unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;
    use wasm_bindgen_test::*;

    #[wasm_bindgen_test]
    fn _test_debug_transform_direct() {
        let result = debug_transform_direct();

        // The result should be a JsValue that can be converted to a string
        assert!(!result.is_undefined());
        assert!(!result.is_null());

        // Try to access the code property (assuming the serialized result has a code field)
        let obj = js_sys::Object::from(result);
        let code_prop = js_sys::Reflect::get(&obj, &"code".into()).unwrap();
        assert!(!code_prop.is_undefined());

        // The transformed code should be a string
        assert!(code_prop.is_string());

        // Test the actual output content
        let code_str = code_prop.as_string().unwrap();
        let expected = "var foo = {\n    XAM_CUSTOMER_AD_FUNNEL_NAV_ITEM_VIDEO: '',\n    XAM_MANAGEMENT_REQUEST_HEADLINE: XAM_CUSTOMER_AD_FUNNEL_NAV_ITEM_VIDEO\n};";
        assert_eq!(code_str.trim(), expected);
    }
}
