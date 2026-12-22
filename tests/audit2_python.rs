//! Audit 2026-12: Python class contracts the bridge must refuse rather than break.
//!
//! Each test names the behavior a caller relies on: keyword arguments in a class
//! signature, a public attribute set outside `__init__`, and a factory that
//! returns one of the unit's own classes.

use rattle_anything::lang::python::exports;

fn classes(source: &str) -> Vec<rattle_anything::ts::exports::ExportedClass> {
    exports("unit.py", source).1
}

fn functions(source: &str) -> Vec<rattle_anything::ts::exports::ExportedFn> {
    exports("unit.py", source).0
}

#[test]
fn keyword_only_constructor_keeps_the_class_in_python() {
    let classes =
        classes("class Box:\n    def __init__(self, *, size: int):\n        self._size = size\n");
    let class = classes.first().expect("the class is exported");
    let blocker = class.blocker.as_deref().unwrap_or_default();
    assert!(
        blocker.contains("constructor takes a keyword-only parameter"),
        "blocker was {blocker:?}"
    );
}

#[test]
fn keyword_only_method_keeps_the_class_in_python() {
    let classes = classes(
        "class Greeter:\n    def __init__(self, prefix: str):\n        self._prefix = prefix\n\n    def greet(self, name: str, *, loud: bool = False) -> str:\n        return name\n",
    );
    let class = classes.first().expect("the class is exported");
    let method = class
        .methods
        .iter()
        .find(|m| m.name == "greet")
        .expect("the method is exported");
    let blocker = method.blocker.as_deref().unwrap_or_default();
    assert!(
        blocker.contains("keyword-only parameter"),
        "blocker was {blocker:?}"
    );
}

#[test]
fn public_attribute_set_outside_init_keeps_the_class_in_python() {
    let direct = classes(
        "class User:\n    def __init__(self):\n        self._name = 'a'\n\n    def rename(self, name: str) -> str:\n        self.name = name\n        return name\n",
    );
    let blocker = direct[0].blocker.as_deref().unwrap_or_default();
    assert!(
        blocker.contains("public attribute `name` set by `rename`"),
        "blocker was {blocker:?}"
    );

    let through_setattr = classes(
        "class Hidden:\n    def __init__(self):\n        self._v = 1\n\n    def publish(self) -> int:\n        setattr(self, 'value', self._v)\n        return self._v\n",
    );
    let blocker = through_setattr[0].blocker.as_deref().unwrap_or_default();
    assert!(
        blocker.contains("public attribute `value` set by `publish`"),
        "blocker was {blocker:?}"
    );
}

#[test]
fn private_attributes_still_cross() {
    let classes = classes(
        "class Point:\n    def __init__(self, x: int):\n        self._x = x\n\n    def get(self) -> int:\n        return self._x\n",
    );
    assert_eq!(classes[0].blocker, None);
}

#[test]
fn a_factory_that_returns_the_units_class_stays_in_python() {
    let functions = functions(
        "class User:\n    def __init__(self, name: str):\n        self._name = name\n\n\ndef make(name: str) -> User:\n    return User(name)\n",
    );
    let make = functions
        .iter()
        .find(|f| f.name == "make")
        .expect("the factory is exported");
    let blocker = make.blocker.as_deref().unwrap_or_default();
    assert!(
        blocker.contains("returns an instance of `User`"),
        "blocker was {blocker:?}"
    );
}

#[test]
fn a_literal_string_hint_is_not_a_class_instance() {
    let functions = functions(
        "from typing import Literal\n\nclass User:\n    def __init__(self, name: str):\n        self._name = name\n\ndef label() -> Literal[\"User\"]:\n    return \"User\"\n",
    );
    let label = functions
        .iter()
        .find(|f| f.name == "label")
        .expect("label is exported");
    assert_eq!(label.blocker, None);
}

#[test]
fn a_nested_class_does_not_block_its_outer_class() {
    let classes = classes(
        "class Outer:\n    def __init__(self):\n        self._value = 1\n\n    class Inner:\n        def __init__(self):\n            self.value = 1\n",
    );
    let outer = classes
        .iter()
        .find(|c| c.name == "Outer")
        .expect("Outer is exported");
    assert_eq!(outer.blocker, None);
}

#[test]
fn a_factory_through_a_type_alias_stays_in_python() {
    let functions = functions(
        "from typing import TypeAlias\n\nclass User:\n    def __init__(self, name: str):\n        self._name = name\n\nU: TypeAlias = User\n\ndef make(name: str) -> U:\n    return User(name)\n",
    );
    let make = functions
        .iter()
        .find(|f| f.name == "make")
        .expect("the factory is exported");
    let blocker = make.blocker.as_deref().unwrap_or_default();
    assert!(
        blocker.contains("returns an instance of `User`"),
        "blocker was {blocker:?}"
    );
}

#[test]
fn annotated_metadata_is_not_a_returned_instance() {
    let functions = functions(
        "from typing import Annotated\n\nclass User:\n    def __init__(self, name: str):\n        self._name = name\n\ndef label() -> Annotated[int, User]:\n    return 1\n\ndef make() -> Annotated[User, 'tag']:\n    return User('a')\n",
    );
    let label = functions
        .iter()
        .find(|f| f.name == "label")
        .expect("label is exported");
    assert_eq!(label.blocker, None);
    let make = functions
        .iter()
        .find(|f| f.name == "make")
        .expect("make is exported");
    let blocker = make.blocker.as_deref().unwrap_or_default();
    assert!(
        blocker.contains("returns an instance of `User`"),
        "blocker was {blocker:?}"
    );
}

#[test]
fn a_quoted_forward_reference_is_a_returned_instance() {
    let functions = functions(
        "from typing import Optional\n\nclass User:\n    def __init__(self, name: str):\n        self._name = name\n\ndef make() -> Optional[\"User\"]:\n    return User('a')\n",
    );
    let make = functions
        .iter()
        .find(|f| f.name == "make")
        .expect("make is exported");
    let blocker = make.blocker.as_deref().unwrap_or_default();
    assert!(
        blocker.contains("returns an instance of `User`"),
        "blocker was {blocker:?}"
    );
}

#[test]
fn a_nested_class_body_can_write_outer_attributes() {
    let classes = classes(
        "class Outer:\n    def __init__(self):\n        self._value = 1\n        class Inner:\n            self.value = 1\n",
    );
    let outer = classes
        .iter()
        .find(|c| c.name == "Outer")
        .expect("Outer is exported");
    let blocker = outer.blocker.as_deref().unwrap_or_default();
    assert!(
        blocker.contains("public attribute `value` set by `__init__`"),
        "blocker was {blocker:?}"
    );
}

#[test]
fn a_plain_return_type_is_not_blocked() {
    let functions = functions("def double(x: int) -> int:\n    return x * 2\n");
    assert_eq!(functions[0].blocker, None);
}

#[test]
fn a_top_level_keyword_only_function_still_crosses() {
    let functions =
        functions("def scale(x: float, *, factor: float = 2.0) -> float:\n    return x * factor\n");
    assert_eq!(functions[0].blocker, None);
    assert!(functions[0].params.iter().any(|p| p.keyword_only));
}

#[test]
fn a_nested_function_only_writes_through_a_captured_receiver() {
    for (param, captured) in [("self", false), ("self: object", false), ("", true)] {
        let source = format!(
            "class Outer:\n    def __init__(self):\n        self._x = 1\n    def clone(self) -> int:\n        def helper({param}):\n            self.value = 1\n        return 1\n"
        );
        let item = &classes(&source)[0];
        assert_eq!(item.blocker.is_some(), captured, "{item:?}");
    }
}

#[test]
fn generic_factories_preserve_type_arguments_before_dialect_mapping() {
    let source = "from typing import TypeAlias\nclass User: pass\nclass string: pass\nU: TypeAlias = User\ndef make() -> tuple[U, int]: return (User(),1)\ndef label() -> str: return 'ok'\n";
    let exported = functions(source);
    assert!(
        exported[0]
            .blocker
            .as_deref()
            .is_some_and(|s| s.contains("User")),
        "{:?}",
        exported[0]
    );
    assert_eq!(exported[1].blocker, None);
}
