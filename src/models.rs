use clippy_utils::res::MaybeDef;
use clippy_utils::{return_ty, sym};
use rustc_hir::{FnSig, ImplItem, ImplItemKind, OwnerId};
use rustc_lint::LateContext;
use rustc_middle::ty::{Adt, Ty};
use rustc_span::Symbol;
use std::fmt::Formatter;

#[derive(PartialEq, Eq, Debug, Copy, Clone)]
pub(super) enum FnVisibility {
    Public,
    Restricted,
}

#[derive(PartialEq, Eq, Debug, Copy, Clone)]
pub(super) enum MethodKind {
    Constructor(FnVisibility),
    Method(FnVisibility),
}

pub(super) struct MethodMetadata {
    kind: MethodKind,
    name: Symbol,
}

impl MethodMetadata {
    pub(super) fn from<'tcx>(
        cx: &LateContext<'tcx>,
        impl_item: &ImplItem<'_>,
        self_ty: Ty<'tcx>,
    ) -> Option<Self> {
        let ImplItemKind::Fn(fn_sig, _) = &impl_item.kind else {
            return None;
        };
        let name = impl_item.ident.name;
        let visibility = cx.tcx.visibility(impl_item.owner_id.def_id);

        if is_constructor(fn_sig, cx, impl_item.owner_id, self_ty) {
            Some(Self {
                kind: if visibility.is_public() {
                    MethodKind::Constructor(FnVisibility::Public)
                } else {
                    MethodKind::Constructor(FnVisibility::Restricted)
                },
                name,
            })
        } else if input_has_self(fn_sig) && visibility.is_public() {
            Some(Self {
                kind: MethodKind::Method(FnVisibility::Public),
                name,
            })
        } else if input_has_self(fn_sig) && !visibility.is_public() {
            Some(Self {
                kind: MethodKind::Method(FnVisibility::Restricted),
                name,
            })
        } else {
            None
        }
    }

    pub(super) fn priority(&self) -> u8 {
        match self.kind {
            MethodKind::Constructor(FnVisibility::Public) => 0,
            MethodKind::Constructor(FnVisibility::Restricted) => 1,
            MethodKind::Method(FnVisibility::Public) => 2,
            MethodKind::Method(FnVisibility::Restricted) => 3,
        }
    }
}

impl std::fmt::Display for MethodMetadata {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result<(), std::fmt::Error> {
        let (kind, visibility) = match self.kind {
            MethodKind::Constructor(visibility) => ("Constructor", visibility),
            MethodKind::Method(visibility) => ("Method", visibility),
        };
        write!(f, "[{visibility:?}]{kind}({})", self.name)
    }
}

/// Checks whether an associated function is constructor-like.
///
/// It must have no receiver and return the implementing type directly, as
/// `Option<implementing type>`, or as the first type parameter of `Result`.
fn is_constructor<'tcx>(
    fn_sig: &FnSig<'_>,
    cx: &LateContext<'tcx>,
    impl_item_owner_id: OwnerId,
    self_ty: Ty<'tcx>,
) -> bool {
    if input_has_self(fn_sig) {
        return false;
    }

    // Check if the return type matches the struct type
    let ret_ty = return_ty(cx, impl_item_owner_id);

    // Direct match: returns Self or the struct type
    if ret_ty == self_ty {
        return true;
    }

    // Check for Option<Self> or Result<Self, _>.
    if (ret_ty.is_diag_item(cx, sym::Option) || ret_ty.is_diag_item(cx, sym::Result))
        && let Adt(_, args) = ret_ty.kind()
        && let Some(inner_ty) = args.first().and_then(|arg| arg.as_type())
        && inner_ty == self_ty
    {
        return true;
    }

    false
}

/// Checks whether the function has a receiver (`self`, `&self`, `&mut self`, etc.).
fn input_has_self(fn_sig: &FnSig<'_>) -> bool {
    fn_sig.decl.implicit_self().has_implicit_self()
}
