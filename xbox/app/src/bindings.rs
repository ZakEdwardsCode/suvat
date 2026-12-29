#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AcceleratorKeyEventArgs(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    AcceleratorKeyEventArgs,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl windows_core::RuntimeType for AcceleratorKeyEventArgs {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IAcceleratorKeyEventArgs>();
}
unsafe impl windows_core::Interface for AcceleratorKeyEventArgs {
    type Vtable = <IAcceleratorKeyEventArgs as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IAcceleratorKeyEventArgs as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl core::ops::Deref for AcceleratorKeyEventArgs {
    type Target = IAcceleratorKeyEventArgs;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
impl windows_core::RuntimeName for AcceleratorKeyEventArgs {
    const NAME: &'static str = "Windows.UI.Core.AcceleratorKeyEventArgs";
}
unsafe impl Send for AcceleratorKeyEventArgs {}
unsafe impl Sync for AcceleratorKeyEventArgs {}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct ActivationKind(pub i32);
impl ActivationKind {
    pub const Launch: Self = Self(0);
    pub const Search: Self = Self(1);
    pub const ShareTarget: Self = Self(2);
    pub const File: Self = Self(3);
    pub const Protocol: Self = Self(4);
    pub const FileOpenPicker: Self = Self(5);
    pub const FileSavePicker: Self = Self(6);
    pub const CachedFileUpdater: Self = Self(7);
    pub const ContactPicker: Self = Self(8);
    pub const Device: Self = Self(9);
    pub const PrintTaskSettings: Self = Self(10);
    pub const CameraSettings: Self = Self(11);
    pub const RestrictedLaunch: Self = Self(12);
    pub const AppointmentsProvider: Self = Self(13);
    pub const Contact: Self = Self(14);
    pub const LockScreenCall: Self = Self(15);
    pub const VoiceCommand: Self = Self(16);
    pub const LockScreen: Self = Self(17);
    pub const PickerReturned: Self = Self(1000);
    pub const WalletAction: Self = Self(1001);
    pub const PickFileContinuation: Self = Self(1002);
    pub const PickSaveFileContinuation: Self = Self(1003);
    pub const PickFolderContinuation: Self = Self(1004);
    pub const WebAuthenticationBrokerContinuation: Self = Self(1005);
    pub const WebAccountProvider: Self = Self(1006);
    pub const ComponentUI: Self = Self(1007);
    pub const ProtocolForResults: Self = Self(1009);
    pub const ToastNotification: Self = Self(1010);
    pub const Print3DWorkflow: Self = Self(1011);
    pub const DialReceiver: Self = Self(1012);
    pub const DevicePairing: Self = Self(1013);
    pub const UserDataAccountsProvider: Self = Self(1014);
    pub const FilePickerExperience: Self = Self(1015);
    pub const LockScreenComponent: Self = Self(1016);
    pub const ContactPanel: Self = Self(1017);
    pub const PrintWorkflowForegroundTask: Self = Self(1018);
    pub const GameUIProvider: Self = Self(1019);
    pub const StartupTask: Self = Self(1020);
    pub const CommandLineLaunch: Self = Self(1021);
    pub const BarcodeScannerProvider: Self = Self(1022);
    pub const PrintSupportJobUI: Self = Self(1023);
    pub const PrintSupportSettingsUI: Self = Self(1024);
    pub const PhoneCallActivation: Self = Self(1025);
    pub const VpnForeground: Self = Self(1026);
    pub const PrintSupportEnterpriseManagementUI: Self = Self(1027);
}
impl windows_core::imp::TypeKind for ActivationKind {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for ActivationKind {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Windows.ApplicationModel.Activation.ActivationKind;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Windows.ApplicationModel.Activation.ActivationKind",
    );
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AppInstallerInfo(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    AppInstallerInfo,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl windows_core::RuntimeType for AppInstallerInfo {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IAppInstallerInfo>();
}
unsafe impl windows_core::Interface for AppInstallerInfo {
    type Vtable = <IAppInstallerInfo as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IAppInstallerInfo as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl core::ops::Deref for AppInstallerInfo {
    type Target = IAppInstallerInfo;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
impl windows_core::RuntimeName for AppInstallerInfo {
    const NAME: &'static str = "Windows.ApplicationModel.AppInstallerInfo";
}
unsafe impl Send for AppInstallerInfo {}
unsafe impl Sync for AppInstallerInfo {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AppListEntry(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    AppListEntry,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl windows_core::RuntimeType for AppListEntry {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IAppListEntry>();
}
unsafe impl windows_core::Interface for AppListEntry {
    type Vtable = <IAppListEntry as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IAppListEntry as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl core::ops::Deref for AppListEntry {
    type Target = IAppListEntry;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
impl windows_core::RuntimeName for AppListEntry {
    const NAME: &'static str = "Windows.ApplicationModel.Core.AppListEntry";
}
unsafe impl Send for AppListEntry {}
unsafe impl Sync for AppListEntry {}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct AppRestartFailureReason(pub i32);
impl AppRestartFailureReason {
    pub const RestartPending: Self = Self(0);
    pub const NotInForeground: Self = Self(1);
    pub const InvalidUser: Self = Self(2);
    pub const Other: Self = Self(3);
}
impl windows_core::imp::TypeKind for AppRestartFailureReason {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for AppRestartFailureReason {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Windows.ApplicationModel.Core.AppRestartFailureReason;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Windows.ApplicationModel.Core.AppRestartFailureReason",
    );
}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct AppViewBackButtonVisibility(pub i32);
impl AppViewBackButtonVisibility {
    pub const Visible: Self = Self(0);
    pub const Collapsed: Self = Self(1);
    pub const Disabled: Self = Self(2);
}
impl windows_core::imp::TypeKind for AppViewBackButtonVisibility {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for AppViewBackButtonVisibility {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Windows.UI.Core.AppViewBackButtonVisibility;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::from_slice(b"Windows.UI.Core.AppViewBackButtonVisibility");
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ApplicationData(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    ApplicationData,
    windows_core::IUnknown,
    windows_core::IInspectable
);
windows_core::imp::required_hierarchy!(ApplicationData, IClosable);
impl ApplicationData {
    pub(crate) fn Current() -> windows_core::Result<Self> {
        Self::IApplicationDataStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Current)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        })
    }
    pub(crate) fn GetForUserAsync<P0>(
        user: P0,
    ) -> windows_core::Result<windows_future::IAsyncOperation<Self>>
    where
        P0: windows_core::Param<User>,
    {
        Self::IApplicationDataStatics2(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).GetForUserAsync)(
                windows_core::Interface::as_raw(this),
                user.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        })
    }
    fn IApplicationDataStatics<
        R,
        F: FnOnce(&IApplicationDataStatics) -> windows_core::Result<R>,
    >(
        callback: F,
    ) -> windows_core::Result<R> {
        static SHARED: windows_core::imp::FactoryCache<ApplicationData, IApplicationDataStatics> =
            windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
    fn IApplicationDataStatics2<
        R,
        F: FnOnce(&IApplicationDataStatics2) -> windows_core::Result<R>,
    >(
        callback: F,
    ) -> windows_core::Result<R> {
        static SHARED: windows_core::imp::FactoryCache<ApplicationData, IApplicationDataStatics2> =
            windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
}
impl windows_core::RuntimeType for ApplicationData {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IApplicationData>();
}
unsafe impl windows_core::Interface for ApplicationData {
    type Vtable = <IApplicationData as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IApplicationData as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl core::ops::Deref for ApplicationData {
    type Target = IApplicationData;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
impl windows_core::RuntimeName for ApplicationData {
    const NAME: &'static str = "Windows.Storage.ApplicationData";
}
unsafe impl Send for ApplicationData {}
unsafe impl Sync for ApplicationData {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ApplicationDataContainer(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    ApplicationDataContainer,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl windows_core::RuntimeType for ApplicationDataContainer {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IApplicationDataContainer>();
}
unsafe impl windows_core::Interface for ApplicationDataContainer {
    type Vtable = <IApplicationDataContainer as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IApplicationDataContainer as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl core::ops::Deref for ApplicationDataContainer {
    type Target = IApplicationDataContainer;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
impl windows_core::RuntimeName for ApplicationDataContainer {
    const NAME: &'static str = "Windows.Storage.ApplicationDataContainer";
}
unsafe impl Send for ApplicationDataContainer {}
unsafe impl Sync for ApplicationDataContainer {}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct ApplicationDataLocality(pub i32);
impl ApplicationDataLocality {
    pub const Local: Self = Self(0);
    pub const Roaming: Self = Self(1);
    pub const Temporary: Self = Self(2);
    pub const LocalCache: Self = Self(3);
    pub const SharedLocal: Self = Self(4);
}
impl windows_core::imp::TypeKind for ApplicationDataLocality {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for ApplicationDataLocality {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Windows.Storage.ApplicationDataLocality;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::from_slice(b"Windows.Storage.ApplicationDataLocality");
}
windows_core::imp::define_interface!(
    ApplicationDataSetVersionHandler,
    ApplicationDataSetVersionHandler_Vtbl,
    0xa05791e6_cc9f_4687_acab_a364fd785463
);
impl windows_core::RuntimeType for ApplicationDataSetVersionHandler {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_interface::<Self>();
}
impl ApplicationDataSetVersionHandler {
    pub(crate) fn new<F: Fn(windows_core::Ref<SetVersionRequest>) + Send + Sync + 'static>(
        invoke: F,
    ) -> Self {
        let com = windows_core::imp::DelegateBox::<Self, F>::new(
            &ApplicationDataSetVersionHandlerBox::<F>::VTABLE,
            invoke,
        );
        unsafe { core::mem::transmute(windows_core::imp::box_new(com)) }
    }
}
#[repr(C)]
pub struct ApplicationDataSetVersionHandler_Vtbl {
    base__: windows_core::IUnknown_Vtbl,
    Invoke: unsafe extern "system" fn(
        this: *mut core::ffi::c_void,
        setversionrequest: *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
struct ApplicationDataSetVersionHandlerBox<
    F: Fn(windows_core::Ref<SetVersionRequest>) + Send + Sync + 'static,
>(core::marker::PhantomData<(fn() -> F,)>);
impl<F: Fn(windows_core::Ref<SetVersionRequest>) + Send + Sync + 'static>
    ApplicationDataSetVersionHandlerBox<F>
{
    const VTABLE : ApplicationDataSetVersionHandler_Vtbl < > = ApplicationDataSetVersionHandler_Vtbl::< > { base__ : windows_core::IUnknown_Vtbl { QueryInterface : windows_core::imp::DelegateBox::< ApplicationDataSetVersionHandler , F >::QueryInterface , AddRef : windows_core::imp::DelegateBox::< ApplicationDataSetVersionHandler , F >::AddRef , Release : windows_core::imp::DelegateBox::< ApplicationDataSetVersionHandler , F >::Release , } , Invoke : Self::Invoke , } ;
    unsafe extern "system" fn Invoke(
        this: *mut core::ffi::c_void,
        setversionrequest: *mut core::ffi::c_void,
    ) -> windows_core::HRESULT {
        unsafe {
            let this = &*(this as *mut *mut core::ffi::c_void
                as *mut windows_core::imp::DelegateBox<ApplicationDataSetVersionHandler, F>);
            (this.invoke)(core::mem::transmute_copy(&setversionrequest));
            windows_core::HRESULT(0)
        }
    }
}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct ApplicationExecutionState(pub i32);
impl ApplicationExecutionState {
    pub const NotRunning: Self = Self(0);
    pub const Running: Self = Self(1);
    pub const Suspended: Self = Self(2);
    pub const Terminated: Self = Self(3);
    pub const ClosedByUser: Self = Self(4);
}
impl windows_core::imp::TypeKind for ApplicationExecutionState {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for ApplicationExecutionState {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Windows.ApplicationModel.Activation.ApplicationExecutionState;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Windows.ApplicationModel.Activation.ApplicationExecutionState",
    );
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ApplicationView(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    ApplicationView,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl ApplicationView {
    pub(crate) fn TryUnsnapToFullscreen() -> windows_core::Result<bool> {
        Self::IApplicationViewFullscreenStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).TryUnsnapToFullscreen)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    pub(crate) fn GetApplicationViewIdForWindow<P0>(window: P0) -> windows_core::Result<i32>
    where
        P0: windows_core::Param<ICoreWindow>,
    {
        Self::IApplicationViewInteropStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).GetApplicationViewIdForWindow)(
                windows_core::Interface::as_raw(this),
                window.param().abi(),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    pub(crate) fn Value() -> windows_core::Result<ApplicationViewState> {
        Self::IApplicationViewStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Value)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    pub(crate) fn TryUnsnap() -> windows_core::Result<bool> {
        Self::IApplicationViewStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).TryUnsnap)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    pub(crate) fn GetForCurrentView() -> windows_core::Result<Self> {
        Self::IApplicationViewStatics2(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).GetForCurrentView)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        })
    }
    pub(crate) fn TerminateAppOnFinalViewClose() -> windows_core::Result<bool> {
        Self::IApplicationViewStatics2(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).TerminateAppOnFinalViewClose)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    pub(crate) fn SetTerminateAppOnFinalViewClose(value: bool) -> windows_core::Result<()> {
        Self::IApplicationViewStatics2(|this| unsafe {
            (windows_core::Interface::vtable(this).SetTerminateAppOnFinalViewClose)(
                windows_core::Interface::as_raw(this),
                value,
            )
            .ok()
        })
    }
    pub(crate) fn PreferredLaunchWindowingMode()
    -> windows_core::Result<ApplicationViewWindowingMode> {
        Self::IApplicationViewStatics3(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).PreferredLaunchWindowingMode)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    pub(crate) fn SetPreferredLaunchWindowingMode(
        value: ApplicationViewWindowingMode,
    ) -> windows_core::Result<()> {
        Self::IApplicationViewStatics3(|this| unsafe {
            (windows_core::Interface::vtable(this).SetPreferredLaunchWindowingMode)(
                windows_core::Interface::as_raw(this),
                value,
            )
            .ok()
        })
    }
    pub(crate) fn PreferredLaunchViewSize() -> windows_core::Result<Size> {
        Self::IApplicationViewStatics3(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).PreferredLaunchViewSize)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    pub(crate) fn SetPreferredLaunchViewSize(value: Size) -> windows_core::Result<()> {
        Self::IApplicationViewStatics3(|this| unsafe {
            (windows_core::Interface::vtable(this).SetPreferredLaunchViewSize)(
                windows_core::Interface::as_raw(this),
                value,
            )
            .ok()
        })
    }
    pub(crate) fn ClearAllPersistedState() -> windows_core::Result<()> {
        Self::IApplicationViewStatics4(|this| unsafe {
            (windows_core::Interface::vtable(this).ClearAllPersistedState)(
                windows_core::Interface::as_raw(this),
            )
            .ok()
        })
    }
    pub(crate) fn ClearPersistedState(key: &str) -> windows_core::Result<()> {
        Self::IApplicationViewStatics4(|this| unsafe {
            (windows_core::Interface::vtable(this).ClearPersistedState)(
                windows_core::Interface::as_raw(this),
                core::mem::transmute_copy(&windows_core::HSTRING::from(key)),
            )
            .ok()
        })
    }
    fn IApplicationViewFullscreenStatics<
        R,
        F: FnOnce(&IApplicationViewFullscreenStatics) -> windows_core::Result<R>,
    >(
        callback: F,
    ) -> windows_core::Result<R> {
        static SHARED: windows_core::imp::FactoryCache<
            ApplicationView,
            IApplicationViewFullscreenStatics,
        > = windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
    fn IApplicationViewInteropStatics<
        R,
        F: FnOnce(&IApplicationViewInteropStatics) -> windows_core::Result<R>,
    >(
        callback: F,
    ) -> windows_core::Result<R> {
        static SHARED: windows_core::imp::FactoryCache<
            ApplicationView,
            IApplicationViewInteropStatics,
        > = windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
    fn IApplicationViewStatics<
        R,
        F: FnOnce(&IApplicationViewStatics) -> windows_core::Result<R>,
    >(
        callback: F,
    ) -> windows_core::Result<R> {
        static SHARED: windows_core::imp::FactoryCache<ApplicationView, IApplicationViewStatics> =
            windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
    fn IApplicationViewStatics2<
        R,
        F: FnOnce(&IApplicationViewStatics2) -> windows_core::Result<R>,
    >(
        callback: F,
    ) -> windows_core::Result<R> {
        static SHARED: windows_core::imp::FactoryCache<ApplicationView, IApplicationViewStatics2> =
            windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
    fn IApplicationViewStatics3<
        R,
        F: FnOnce(&IApplicationViewStatics3) -> windows_core::Result<R>,
    >(
        callback: F,
    ) -> windows_core::Result<R> {
        static SHARED: windows_core::imp::FactoryCache<ApplicationView, IApplicationViewStatics3> =
            windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
    fn IApplicationViewStatics4<
        R,
        F: FnOnce(&IApplicationViewStatics4) -> windows_core::Result<R>,
    >(
        callback: F,
    ) -> windows_core::Result<R> {
        static SHARED: windows_core::imp::FactoryCache<ApplicationView, IApplicationViewStatics4> =
            windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
}
impl windows_core::RuntimeType for ApplicationView {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IApplicationView>();
}
unsafe impl windows_core::Interface for ApplicationView {
    type Vtable = <IApplicationView as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IApplicationView as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl core::ops::Deref for ApplicationView {
    type Target = IApplicationView;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
impl windows_core::RuntimeName for ApplicationView {
    const NAME: &'static str = "Windows.UI.ViewManagement.ApplicationView";
}
unsafe impl Send for ApplicationView {}
unsafe impl Sync for ApplicationView {}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct ApplicationViewBoundsMode(pub i32);
impl ApplicationViewBoundsMode {
    pub const UseVisible: Self = Self(0);
    pub const UseCoreWindow: Self = Self(1);
}
impl windows_core::imp::TypeKind for ApplicationViewBoundsMode {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for ApplicationViewBoundsMode {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Windows.UI.ViewManagement.ApplicationViewBoundsMode;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Windows.UI.ViewManagement.ApplicationViewBoundsMode",
    );
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ApplicationViewConsolidatedEventArgs(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    ApplicationViewConsolidatedEventArgs,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl windows_core::RuntimeType for ApplicationViewConsolidatedEventArgs {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IApplicationViewConsolidatedEventArgs>();
}
unsafe impl windows_core::Interface for ApplicationViewConsolidatedEventArgs {
    type Vtable = <IApplicationViewConsolidatedEventArgs as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID =
        <IApplicationViewConsolidatedEventArgs as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl core::ops::Deref for ApplicationViewConsolidatedEventArgs {
    type Target = IApplicationViewConsolidatedEventArgs;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
impl windows_core::RuntimeName for ApplicationViewConsolidatedEventArgs {
    const NAME: &'static str = "Windows.UI.ViewManagement.ApplicationViewConsolidatedEventArgs";
}
unsafe impl Send for ApplicationViewConsolidatedEventArgs {}
unsafe impl Sync for ApplicationViewConsolidatedEventArgs {}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct ApplicationViewMode(pub i32);
impl ApplicationViewMode {
    pub const Default: Self = Self(0);
    pub const CompactOverlay: Self = Self(1);
}
impl windows_core::imp::TypeKind for ApplicationViewMode {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for ApplicationViewMode {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Windows.UI.ViewManagement.ApplicationViewMode;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Windows.UI.ViewManagement.ApplicationViewMode",
    );
}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct ApplicationViewOrientation(pub i32);
impl ApplicationViewOrientation {
    pub const Landscape: Self = Self(0);
    pub const Portrait: Self = Self(1);
}
impl windows_core::imp::TypeKind for ApplicationViewOrientation {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for ApplicationViewOrientation {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Windows.UI.ViewManagement.ApplicationViewOrientation;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Windows.UI.ViewManagement.ApplicationViewOrientation",
    );
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ApplicationViewScaling(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    ApplicationViewScaling,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl ApplicationViewScaling {
    pub(crate) fn DisableLayoutScaling() -> windows_core::Result<bool> {
        Self::IApplicationViewScalingStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).DisableLayoutScaling)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    pub(crate) fn TrySetDisableLayoutScaling(
        disablelayoutscaling: bool,
    ) -> windows_core::Result<bool> {
        Self::IApplicationViewScalingStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).TrySetDisableLayoutScaling)(
                windows_core::Interface::as_raw(this),
                disablelayoutscaling,
                &mut result__,
            )
            .map(|| result__)
        })
    }
    fn IApplicationViewScalingStatics<
        R,
        F: FnOnce(&IApplicationViewScalingStatics) -> windows_core::Result<R>,
    >(
        callback: F,
    ) -> windows_core::Result<R> {
        static SHARED: windows_core::imp::FactoryCache<
            ApplicationViewScaling,
            IApplicationViewScalingStatics,
        > = windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
}
impl windows_core::RuntimeType for ApplicationViewScaling {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IApplicationViewScaling>();
}
unsafe impl windows_core::Interface for ApplicationViewScaling {
    type Vtable = <IApplicationViewScaling as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IApplicationViewScaling as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl core::ops::Deref for ApplicationViewScaling {
    type Target = IApplicationViewScaling;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
impl windows_core::RuntimeName for ApplicationViewScaling {
    const NAME: &'static str = "Windows.UI.ViewManagement.ApplicationViewScaling";
}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct ApplicationViewState(pub i32);
impl ApplicationViewState {
    pub const FullScreenLandscape: Self = Self(0);
    pub const Filled: Self = Self(1);
    pub const Snapped: Self = Self(2);
    pub const FullScreenPortrait: Self = Self(3);
}
impl windows_core::imp::TypeKind for ApplicationViewState {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for ApplicationViewState {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Windows.UI.ViewManagement.ApplicationViewState;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Windows.UI.ViewManagement.ApplicationViewState",
    );
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ApplicationViewTitleBar(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    ApplicationViewTitleBar,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl windows_core::RuntimeType for ApplicationViewTitleBar {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IApplicationViewTitleBar>();
}
unsafe impl windows_core::Interface for ApplicationViewTitleBar {
    type Vtable = <IApplicationViewTitleBar as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IApplicationViewTitleBar as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl core::ops::Deref for ApplicationViewTitleBar {
    type Target = IApplicationViewTitleBar;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
impl windows_core::RuntimeName for ApplicationViewTitleBar {
    const NAME: &'static str = "Windows.UI.ViewManagement.ApplicationViewTitleBar";
}
unsafe impl Send for ApplicationViewTitleBar {}
unsafe impl Sync for ApplicationViewTitleBar {}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct ApplicationViewWindowingMode(pub i32);
impl ApplicationViewWindowingMode {
    pub const Auto: Self = Self(0);
    pub const PreferredLaunchViewSize: Self = Self(1);
    pub const FullScreen: Self = Self(2);
    pub const CompactOverlay: Self = Self(3);
    pub const Maximized: Self = Self(4);
}
impl windows_core::imp::TypeKind for ApplicationViewWindowingMode {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for ApplicationViewWindowingMode {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Windows.UI.ViewManagement.ApplicationViewWindowingMode;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Windows.UI.ViewManagement.ApplicationViewWindowingMode",
    );
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AsyncOperationCompletedHandler<TResult>(
    windows_core::IUnknown,
    core::marker::PhantomData<TResult>,
)
where
    TResult: windows_core::RuntimeType + 'static;
unsafe impl<TResult: windows_core::RuntimeType + 'static> windows_core::Interface
    for AsyncOperationCompletedHandler<TResult>
{
    type Vtable = AsyncOperationCompletedHandler_Vtbl<TResult>;
    const IID: windows_core::GUID =
        windows_core::GUID::from_signature(<Self as windows_core::RuntimeType>::SIGNATURE);
}
impl<TResult: windows_core::RuntimeType + 'static> windows_core::RuntimeType
    for AsyncOperationCompletedHandler<TResult>
{
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::new()
        .push_slice(b"pinterface({fcdcf02c-e5d8-4478-915a-4d90b74b83a5}")
        .push_slice(b";")
        .push_other(TResult::SIGNATURE)
        .push_slice(b")");
}
impl<TResult: windows_core::RuntimeType + 'static> AsyncOperationCompletedHandler<TResult> {
    pub(crate) fn new<
        F: Fn(windows_core::Ref<windows_future::IAsyncOperation<TResult>>, AsyncStatus)
            + Send
            + Sync
            + 'static,
    >(
        invoke: F,
    ) -> Self {
        let com = windows_core::imp::DelegateBox::<Self, F>::new(
            &AsyncOperationCompletedHandlerBox::<TResult, F>::VTABLE,
            invoke,
        );
        unsafe { core::mem::transmute(windows_core::imp::box_new(com)) }
    }
}
#[repr(C)]
pub struct AsyncOperationCompletedHandler_Vtbl<TResult>
where
    TResult: windows_core::RuntimeType + 'static,
{
    base__: windows_core::IUnknown_Vtbl,
    Invoke: unsafe extern "system" fn(
        this: *mut core::ffi::c_void,
        asyncinfo: *mut core::ffi::c_void,
        asyncstatus: AsyncStatus,
    ) -> windows_core::HRESULT,
    TResult: core::marker::PhantomData<TResult>,
}
struct AsyncOperationCompletedHandlerBox<
    TResult,
    F: Fn(windows_core::Ref<windows_future::IAsyncOperation<TResult>>, AsyncStatus)
        + Send
        + Sync
        + 'static,
>(core::marker::PhantomData<(TResult, fn() -> F)>)
where
    TResult: windows_core::RuntimeType + 'static;
impl<
    TResult: windows_core::RuntimeType + 'static,
    F: Fn(windows_core::Ref<windows_future::IAsyncOperation<TResult>>, AsyncStatus)
        + Send
        + Sync
        + 'static,
> AsyncOperationCompletedHandlerBox<TResult, F>
{
    const VTABLE: AsyncOperationCompletedHandler_Vtbl<TResult> =
        AsyncOperationCompletedHandler_Vtbl::<TResult> {
            base__:
                windows_core::IUnknown_Vtbl {
                    QueryInterface: windows_core::imp::DelegateBox::<
                        AsyncOperationCompletedHandler<TResult>,
                        F,
                    >::QueryInterface,
                    AddRef: windows_core::imp::DelegateBox::<
                        AsyncOperationCompletedHandler<TResult>,
                        F,
                    >::AddRef,
                    Release: windows_core::imp::DelegateBox::<
                        AsyncOperationCompletedHandler<TResult>,
                        F,
                    >::Release,
                },
            Invoke: Self::Invoke,
            TResult: core::marker::PhantomData::<TResult>,
        };
    unsafe extern "system" fn Invoke(
        this: *mut core::ffi::c_void,
        asyncinfo: *mut core::ffi::c_void,
        asyncstatus: AsyncStatus,
    ) -> windows_core::HRESULT {
        unsafe {
            let this = &*(this as *mut *mut core::ffi::c_void
                as *mut windows_core::imp::DelegateBox<AsyncOperationCompletedHandler<TResult>, F>);
            (this.invoke)(core::mem::transmute_copy(&asyncinfo), asyncstatus);
            windows_core::HRESULT(0)
        }
    }
}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct AsyncStatus(pub i32);
impl AsyncStatus {
    pub const Canceled: Self = Self(2);
    pub const Completed: Self = Self(1);
    pub const Error: Self = Self(3);
    pub const Started: Self = Self(0);
}
impl windows_core::imp::TypeKind for AsyncStatus {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for AsyncStatus {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::from_slice(b"enum(Windows.Foundation.AsyncStatus;i4)");
    const NAME: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::from_slice(b"Windows.Foundation.AsyncStatus");
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AutomationProviderRequestedEventArgs(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    AutomationProviderRequestedEventArgs,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl windows_core::RuntimeType for AutomationProviderRequestedEventArgs {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IAutomationProviderRequestedEventArgs>();
}
unsafe impl windows_core::Interface for AutomationProviderRequestedEventArgs {
    type Vtable = <IAutomationProviderRequestedEventArgs as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID =
        <IAutomationProviderRequestedEventArgs as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl core::ops::Deref for AutomationProviderRequestedEventArgs {
    type Target = IAutomationProviderRequestedEventArgs;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
impl windows_core::RuntimeName for AutomationProviderRequestedEventArgs {
    const NAME: &'static str = "Windows.UI.Core.AutomationProviderRequestedEventArgs";
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BackRequestedEventArgs(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    BackRequestedEventArgs,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl windows_core::RuntimeType for BackRequestedEventArgs {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IBackRequestedEventArgs>();
}
unsafe impl windows_core::Interface for BackRequestedEventArgs {
    type Vtable = <IBackRequestedEventArgs as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IBackRequestedEventArgs as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl core::ops::Deref for BackRequestedEventArgs {
    type Target = IBackRequestedEventArgs;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
impl windows_core::RuntimeName for BackRequestedEventArgs {
    const NAME: &'static str = "Windows.UI.Core.BackRequestedEventArgs";
}
unsafe impl Send for BackRequestedEventArgs {}
unsafe impl Sync for BackRequestedEventArgs {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BackgroundActivatedEventArgs(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    BackgroundActivatedEventArgs,
    windows_core::IUnknown,
    windows_core::IInspectable,
    IBackgroundActivatedEventArgs
);
impl windows_core::RuntimeType for BackgroundActivatedEventArgs {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IBackgroundActivatedEventArgs>();
}
unsafe impl windows_core::Interface for BackgroundActivatedEventArgs {
    type Vtable = <IBackgroundActivatedEventArgs as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IBackgroundActivatedEventArgs as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl core::ops::Deref for BackgroundActivatedEventArgs {
    type Target = IBackgroundActivatedEventArgs;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
impl windows_core::RuntimeName for BackgroundActivatedEventArgs {
    const NAME: &'static str = "Windows.ApplicationModel.Activation.BackgroundActivatedEventArgs";
}
unsafe impl Send for BackgroundActivatedEventArgs {}
unsafe impl Sync for BackgroundActivatedEventArgs {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BasicProperties(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    BasicProperties,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl windows_core::RuntimeType for BasicProperties {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IBasicProperties>();
}
unsafe impl windows_core::Interface for BasicProperties {
    type Vtable = <IBasicProperties as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IBasicProperties as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl core::ops::Deref for BasicProperties {
    type Target = IBasicProperties;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
impl windows_core::RuntimeName for BasicProperties {
    const NAME: &'static str = "Windows.Storage.FileProperties.BasicProperties";
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BatteryReport(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    BatteryReport,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl windows_core::RuntimeType for BatteryReport {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IBatteryReport>();
}
unsafe impl windows_core::Interface for BatteryReport {
    type Vtable = <IBatteryReport as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IBatteryReport as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl core::ops::Deref for BatteryReport {
    type Target = IBatteryReport;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
impl windows_core::RuntimeName for BatteryReport {
    const NAME: &'static str = "Windows.Devices.Power.BatteryReport";
}
unsafe impl Send for BatteryReport {}
unsafe impl Sync for BatteryReport {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CharacterReceivedEventArgs(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    CharacterReceivedEventArgs,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl windows_core::RuntimeType for CharacterReceivedEventArgs {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, ICharacterReceivedEventArgs>();
}
unsafe impl windows_core::Interface for CharacterReceivedEventArgs {
    type Vtable = <ICharacterReceivedEventArgs as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <ICharacterReceivedEventArgs as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl core::ops::Deref for CharacterReceivedEventArgs {
    type Target = ICharacterReceivedEventArgs;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
impl windows_core::RuntimeName for CharacterReceivedEventArgs {
    const NAME: &'static str = "Windows.UI.Core.CharacterReceivedEventArgs";
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ClosestInteractiveBoundsRequestedEventArgs(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    ClosestInteractiveBoundsRequestedEventArgs,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl windows_core::RuntimeType for ClosestInteractiveBoundsRequestedEventArgs {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::for_class::<
        Self,
        IClosestInteractiveBoundsRequestedEventArgs,
    >();
}
unsafe impl windows_core::Interface for ClosestInteractiveBoundsRequestedEventArgs {
    type Vtable = <IClosestInteractiveBoundsRequestedEventArgs as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID =
        <IClosestInteractiveBoundsRequestedEventArgs as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl core::ops::Deref for ClosestInteractiveBoundsRequestedEventArgs {
    type Target = IClosestInteractiveBoundsRequestedEventArgs;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
impl windows_core::RuntimeName for ClosestInteractiveBoundsRequestedEventArgs {
    const NAME: &'static str = "Windows.UI.Core.ClosestInteractiveBoundsRequestedEventArgs";
}
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Color {
    pub a: u8,
    pub r: u8,
    pub g: u8,
    pub b: u8,
}
impl windows_core::imp::TypeKind for Color {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for Color {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::from_slice(b"struct(Windows.UI.Color;u1;u1;u1;u1)");
    const NAME: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::from_slice(b"Windows.UI.Color");
}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct CommonFileQuery(pub i32);
impl CommonFileQuery {
    pub const DefaultQuery: Self = Self(0);
    pub const OrderByName: Self = Self(1);
    pub const OrderByTitle: Self = Self(2);
    pub const OrderByMusicProperties: Self = Self(3);
    pub const OrderBySearchRank: Self = Self(4);
    pub const OrderByDate: Self = Self(5);
}
impl windows_core::imp::TypeKind for CommonFileQuery {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for CommonFileQuery {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Windows.Storage.Search.CommonFileQuery;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::from_slice(b"Windows.Storage.Search.CommonFileQuery");
}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct CommonFolderQuery(pub i32);
impl CommonFolderQuery {
    pub const DefaultQuery: Self = Self(0);
    pub const GroupByYear: Self = Self(100);
    pub const GroupByMonth: Self = Self(101);
    pub const GroupByArtist: Self = Self(102);
    pub const GroupByAlbum: Self = Self(103);
    pub const GroupByAlbumArtist: Self = Self(104);
    pub const GroupByComposer: Self = Self(105);
    pub const GroupByGenre: Self = Self(106);
    pub const GroupByPublishedYear: Self = Self(107);
    pub const GroupByRating: Self = Self(108);
    pub const GroupByTag: Self = Self(109);
    pub const GroupByAuthor: Self = Self(110);
    pub const GroupByType: Self = Self(111);
}
impl windows_core::imp::TypeKind for CommonFolderQuery {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for CommonFolderQuery {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Windows.Storage.Search.CommonFolderQuery;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::from_slice(b"Windows.Storage.Search.CommonFolderQuery");
}
pub struct CoreApplication;
impl CoreApplication {
    pub(crate) fn Id() -> windows_core::Result<String> {
        Self::ICoreApplication(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Id)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| {
                let hstring: windows_core::HSTRING = core::mem::transmute(result__);
                hstring.to_string_lossy()
            })
        })
    }
    pub(crate) fn Suspending<F>(handler: F) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(
                windows_core::Ref<windows_core::IInspectable>,
                windows_core::Ref<SuspendingEventArgs>,
            ) + Send
            + Sync
            + 'static,
    {
        let handler: EventHandler<SuspendingEventArgs> = {
            let com = windows_core::imp::DelegateBox::<EventHandler<SuspendingEventArgs>, F>::new(
                &EventHandlerBox::<SuspendingEventArgs, F>::VTABLE,
                handler,
            );
            unsafe { core::mem::transmute(windows_core::imp::box_new(com)) }
        };
        Self::ICoreApplication(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(this).Suspending)(
                windows_core::Interface::as_raw(this),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                this.clone(),
                token__,
                windows_core::Interface::vtable(this).RemoveSuspending,
            ))
        })
    }
    pub(crate) fn Resuming<F>(handler: F) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(
                windows_core::Ref<windows_core::IInspectable>,
                windows_core::Ref<windows_core::IInspectable>,
            ) + Send
            + Sync
            + 'static,
    {
        let handler: EventHandler<windows_core::IInspectable> = {
            let com =
                windows_core::imp::DelegateBox::<EventHandler<windows_core::IInspectable>, F>::new(
                    &EventHandlerBox::<windows_core::IInspectable, F>::VTABLE,
                    handler,
                );
            unsafe { core::mem::transmute(windows_core::imp::box_new(com)) }
        };
        Self::ICoreApplication(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(this).Resuming)(
                windows_core::Interface::as_raw(this),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                this.clone(),
                token__,
                windows_core::Interface::vtable(this).RemoveResuming,
            ))
        })
    }
    pub(crate) fn Properties() -> windows_core::Result<IPropertySet> {
        Self::ICoreApplication(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Properties)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        })
    }
    pub(crate) fn GetCurrentView() -> windows_core::Result<CoreApplicationView> {
        Self::ICoreApplication(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).GetCurrentView)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        })
    }
    pub(crate) fn Run<P0>(viewsource: P0) -> windows_core::Result<()>
    where
        P0: windows_core::Param<IFrameworkViewSource>,
    {
        Self::ICoreApplication(|this| unsafe {
            (windows_core::Interface::vtable(this).Run)(
                windows_core::Interface::as_raw(this),
                viewsource.param().abi(),
            )
            .ok()
        })
    }
    pub(crate) fn RunWithActivationFactories<P0>(
        activationfactorycallback: P0,
    ) -> windows_core::Result<()>
    where
        P0: windows_core::Param<IGetActivationFactory>,
    {
        Self::ICoreApplication(|this| unsafe {
            (windows_core::Interface::vtable(this).RunWithActivationFactories)(
                windows_core::Interface::as_raw(this),
                activationfactorycallback.param().abi(),
            )
            .ok()
        })
    }
    pub(crate) fn BackgroundActivated<F>(
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(
                windows_core::Ref<windows_core::IInspectable>,
                windows_core::Ref<BackgroundActivatedEventArgs>,
            ) + Send
            + Sync
            + 'static,
    {
        let handler: EventHandler<BackgroundActivatedEventArgs> = {
            let com = windows_core::imp::DelegateBox::< EventHandler < BackgroundActivatedEventArgs > , F >::new (& EventHandlerBox::< BackgroundActivatedEventArgs , F >::VTABLE , handler) ;
            unsafe { core::mem::transmute(windows_core::imp::box_new(com)) }
        };
        Self::ICoreApplication2(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(this).BackgroundActivated)(
                windows_core::Interface::as_raw(this),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                this.clone(),
                token__,
                windows_core::Interface::vtable(this).RemoveBackgroundActivated,
            ))
        })
    }
    pub(crate) fn LeavingBackground<F>(
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(
                windows_core::Ref<windows_core::IInspectable>,
                windows_core::Ref<LeavingBackgroundEventArgs>,
            ) + Send
            + Sync
            + 'static,
    {
        let handler: EventHandler<LeavingBackgroundEventArgs> = {
            let com =
                windows_core::imp::DelegateBox::<EventHandler<LeavingBackgroundEventArgs>, F>::new(
                    &EventHandlerBox::<LeavingBackgroundEventArgs, F>::VTABLE,
                    handler,
                );
            unsafe { core::mem::transmute(windows_core::imp::box_new(com)) }
        };
        Self::ICoreApplication2(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(this).LeavingBackground)(
                windows_core::Interface::as_raw(this),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                this.clone(),
                token__,
                windows_core::Interface::vtable(this).RemoveLeavingBackground,
            ))
        })
    }
    pub(crate) fn EnteredBackground<F>(
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(
                windows_core::Ref<windows_core::IInspectable>,
                windows_core::Ref<EnteredBackgroundEventArgs>,
            ) + Send
            + Sync
            + 'static,
    {
        let handler: EventHandler<EnteredBackgroundEventArgs> = {
            let com =
                windows_core::imp::DelegateBox::<EventHandler<EnteredBackgroundEventArgs>, F>::new(
                    &EventHandlerBox::<EnteredBackgroundEventArgs, F>::VTABLE,
                    handler,
                );
            unsafe { core::mem::transmute(windows_core::imp::box_new(com)) }
        };
        Self::ICoreApplication2(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(this).EnteredBackground)(
                windows_core::Interface::as_raw(this),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                this.clone(),
                token__,
                windows_core::Interface::vtable(this).RemoveEnteredBackground,
            ))
        })
    }
    pub(crate) fn EnablePrelaunch(value: bool) -> windows_core::Result<()> {
        Self::ICoreApplication2(|this| unsafe {
            (windows_core::Interface::vtable(this).EnablePrelaunch)(
                windows_core::Interface::as_raw(this),
                value,
            )
            .ok()
        })
    }
    pub(crate) fn RequestRestartAsync(
        launcharguments: &str,
    ) -> windows_core::Result<windows_future::IAsyncOperation<AppRestartFailureReason>> {
        Self::ICoreApplication3(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).RequestRestartAsync)(
                windows_core::Interface::as_raw(this),
                core::mem::transmute_copy(&windows_core::HSTRING::from(launcharguments)),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        })
    }
    pub(crate) fn RequestRestartForUserAsync<P0>(
        user: P0,
        launcharguments: &str,
    ) -> windows_core::Result<windows_future::IAsyncOperation<AppRestartFailureReason>>
    where
        P0: windows_core::Param<User>,
    {
        Self::ICoreApplication3(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).RequestRestartForUserAsync)(
                windows_core::Interface::as_raw(this),
                user.param().abi(),
                core::mem::transmute_copy(&windows_core::HSTRING::from(launcharguments)),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        })
    }
    pub(crate) fn Exit() -> windows_core::Result<()> {
        Self::ICoreApplicationExit(|this| unsafe {
            (windows_core::Interface::vtable(this).Exit)(windows_core::Interface::as_raw(this)).ok()
        })
    }
    pub(crate) fn Exiting<F>(handler: F) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(
                windows_core::Ref<windows_core::IInspectable>,
                windows_core::Ref<windows_core::IInspectable>,
            ) + Send
            + Sync
            + 'static,
    {
        let handler: EventHandler<windows_core::IInspectable> = {
            let com =
                windows_core::imp::DelegateBox::<EventHandler<windows_core::IInspectable>, F>::new(
                    &EventHandlerBox::<windows_core::IInspectable, F>::VTABLE,
                    handler,
                );
            unsafe { core::mem::transmute(windows_core::imp::box_new(com)) }
        };
        Self::ICoreApplicationExit(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(this).Exiting)(
                windows_core::Interface::as_raw(this),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                this.clone(),
                token__,
                windows_core::Interface::vtable(this).RemoveExiting,
            ))
        })
    }
    pub(crate) fn UnhandledErrorDetected<F>(
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(
                windows_core::Ref<windows_core::IInspectable>,
                windows_core::Ref<UnhandledErrorDetectedEventArgs>,
            ) + Send
            + Sync
            + 'static,
    {
        let handler: EventHandler<UnhandledErrorDetectedEventArgs> = {
            let com = windows_core::imp::DelegateBox::<
                EventHandler<UnhandledErrorDetectedEventArgs>,
                F,
            >::new(
                &EventHandlerBox::<UnhandledErrorDetectedEventArgs, F>::VTABLE,
                handler,
            );
            unsafe { core::mem::transmute(windows_core::imp::box_new(com)) }
        };
        Self::ICoreApplicationUnhandledError(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(this).UnhandledErrorDetected)(
                windows_core::Interface::as_raw(this),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                this.clone(),
                token__,
                windows_core::Interface::vtable(this).RemoveUnhandledErrorDetected,
            ))
        })
    }
    pub(crate) fn IncrementApplicationUseCount() -> windows_core::Result<()> {
        Self::ICoreApplicationUseCount(|this| unsafe {
            (windows_core::Interface::vtable(this).IncrementApplicationUseCount)(
                windows_core::Interface::as_raw(this),
            )
            .ok()
        })
    }
    pub(crate) fn DecrementApplicationUseCount() -> windows_core::Result<()> {
        Self::ICoreApplicationUseCount(|this| unsafe {
            (windows_core::Interface::vtable(this).DecrementApplicationUseCount)(
                windows_core::Interface::as_raw(this),
            )
            .ok()
        })
    }
    pub(crate) fn Views()
    -> windows_core::Result<windows_collections::IVectorView<CoreApplicationView>> {
        Self::ICoreImmersiveApplication(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Views)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        })
    }
    pub(crate) fn CreateNewView(
        runtimetype: &str,
        entrypoint: &str,
    ) -> windows_core::Result<CoreApplicationView> {
        Self::ICoreImmersiveApplication(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).CreateNewView)(
                windows_core::Interface::as_raw(this),
                core::mem::transmute_copy(&windows_core::HSTRING::from(runtimetype)),
                core::mem::transmute_copy(&windows_core::HSTRING::from(entrypoint)),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        })
    }
    pub(crate) fn MainView() -> windows_core::Result<CoreApplicationView> {
        Self::ICoreImmersiveApplication(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).MainView)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        })
    }
    pub(crate) fn CreateNewViewFromMainView() -> windows_core::Result<CoreApplicationView> {
        Self::ICoreImmersiveApplication2(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).CreateNewViewFromMainView)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        })
    }
    pub(crate) fn CreateNewViewWithViewSource<P0>(
        viewsource: P0,
    ) -> windows_core::Result<CoreApplicationView>
    where
        P0: windows_core::Param<IFrameworkViewSource>,
    {
        Self::ICoreImmersiveApplication3(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).CreateNewViewWithViewSource)(
                windows_core::Interface::as_raw(this),
                viewsource.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        })
    }
    fn ICoreApplication<R, F: FnOnce(&ICoreApplication) -> windows_core::Result<R>>(
        callback: F,
    ) -> windows_core::Result<R> {
        static SHARED: windows_core::imp::FactoryCache<CoreApplication, ICoreApplication> =
            windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
    fn ICoreApplication2<R, F: FnOnce(&ICoreApplication2) -> windows_core::Result<R>>(
        callback: F,
    ) -> windows_core::Result<R> {
        static SHARED: windows_core::imp::FactoryCache<CoreApplication, ICoreApplication2> =
            windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
    fn ICoreApplication3<R, F: FnOnce(&ICoreApplication3) -> windows_core::Result<R>>(
        callback: F,
    ) -> windows_core::Result<R> {
        static SHARED: windows_core::imp::FactoryCache<CoreApplication, ICoreApplication3> =
            windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
    fn ICoreApplicationExit<R, F: FnOnce(&ICoreApplicationExit) -> windows_core::Result<R>>(
        callback: F,
    ) -> windows_core::Result<R> {
        static SHARED: windows_core::imp::FactoryCache<CoreApplication, ICoreApplicationExit> =
            windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
    fn ICoreApplicationUnhandledError<
        R,
        F: FnOnce(&ICoreApplicationUnhandledError) -> windows_core::Result<R>,
    >(
        callback: F,
    ) -> windows_core::Result<R> {
        static SHARED: windows_core::imp::FactoryCache<
            CoreApplication,
            ICoreApplicationUnhandledError,
        > = windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
    fn ICoreApplicationUseCount<
        R,
        F: FnOnce(&ICoreApplicationUseCount) -> windows_core::Result<R>,
    >(
        callback: F,
    ) -> windows_core::Result<R> {
        static SHARED: windows_core::imp::FactoryCache<CoreApplication, ICoreApplicationUseCount> =
            windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
    fn ICoreImmersiveApplication<
        R,
        F: FnOnce(&ICoreImmersiveApplication) -> windows_core::Result<R>,
    >(
        callback: F,
    ) -> windows_core::Result<R> {
        static SHARED: windows_core::imp::FactoryCache<CoreApplication, ICoreImmersiveApplication> =
            windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
    fn ICoreImmersiveApplication2<
        R,
        F: FnOnce(&ICoreImmersiveApplication2) -> windows_core::Result<R>,
    >(
        callback: F,
    ) -> windows_core::Result<R> {
        static SHARED: windows_core::imp::FactoryCache<
            CoreApplication,
            ICoreImmersiveApplication2,
        > = windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
    fn ICoreImmersiveApplication3<
        R,
        F: FnOnce(&ICoreImmersiveApplication3) -> windows_core::Result<R>,
    >(
        callback: F,
    ) -> windows_core::Result<R> {
        static SHARED: windows_core::imp::FactoryCache<
            CoreApplication,
            ICoreImmersiveApplication3,
        > = windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
}
impl windows_core::RuntimeName for CoreApplication {
    const NAME: &'static str = "Windows.ApplicationModel.Core.CoreApplication";
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CoreApplicationView(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    CoreApplicationView,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl windows_core::RuntimeType for CoreApplicationView {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, ICoreApplicationView>();
}
unsafe impl windows_core::Interface for CoreApplicationView {
    type Vtable = <ICoreApplicationView as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <ICoreApplicationView as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl core::ops::Deref for CoreApplicationView {
    type Target = ICoreApplicationView;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
impl windows_core::RuntimeName for CoreApplicationView {
    const NAME: &'static str = "Windows.ApplicationModel.Core.CoreApplicationView";
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CoreApplicationViewTitleBar(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    CoreApplicationViewTitleBar,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl windows_core::RuntimeType for CoreApplicationViewTitleBar {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, ICoreApplicationViewTitleBar>();
}
unsafe impl windows_core::Interface for CoreApplicationViewTitleBar {
    type Vtable = <ICoreApplicationViewTitleBar as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <ICoreApplicationViewTitleBar as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl core::ops::Deref for CoreApplicationViewTitleBar {
    type Target = ICoreApplicationViewTitleBar;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
impl windows_core::RuntimeName for CoreApplicationViewTitleBar {
    const NAME: &'static str = "Windows.ApplicationModel.Core.CoreApplicationViewTitleBar";
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CoreCursor(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    CoreCursor,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl windows_core::RuntimeType for CoreCursor {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, ICoreCursor>();
}
unsafe impl windows_core::Interface for CoreCursor {
    type Vtable = <ICoreCursor as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <ICoreCursor as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl core::ops::Deref for CoreCursor {
    type Target = ICoreCursor;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
impl windows_core::RuntimeName for CoreCursor {
    const NAME: &'static str = "Windows.UI.Core.CoreCursor";
}
unsafe impl Send for CoreCursor {}
unsafe impl Sync for CoreCursor {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CoreDispatcher(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    CoreDispatcher,
    windows_core::IUnknown,
    windows_core::IInspectable
);
windows_core::imp::required_hierarchy!(CoreDispatcher, ICoreAcceleratorKeys);
impl windows_core::RuntimeType for CoreDispatcher {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, ICoreDispatcher>();
}
unsafe impl windows_core::Interface for CoreDispatcher {
    type Vtable = <ICoreDispatcher as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <ICoreDispatcher as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl core::ops::Deref for CoreDispatcher {
    type Target = ICoreDispatcher;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
impl windows_core::RuntimeName for CoreDispatcher {
    const NAME: &'static str = "Windows.UI.Core.CoreDispatcher";
}
unsafe impl Send for CoreDispatcher {}
unsafe impl Sync for CoreDispatcher {}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct CoreDispatcherPriority(pub i32);
impl CoreDispatcherPriority {
    pub const Idle: Self = Self(-2);
    pub const Low: Self = Self(-1);
    pub const Normal: Self = Self(0);
    pub const High: Self = Self(1);
}
impl windows_core::imp::TypeKind for CoreDispatcherPriority {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for CoreDispatcherPriority {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Windows.UI.Core.CoreDispatcherPriority;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::from_slice(b"Windows.UI.Core.CoreDispatcherPriority");
}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct CoreProcessEventsOption(pub i32);
impl CoreProcessEventsOption {
    pub const ProcessOneAndAllPending: Self = Self(0);
    pub const ProcessOneIfPresent: Self = Self(1);
    pub const ProcessUntilQuit: Self = Self(2);
    pub const ProcessAllIfPresent: Self = Self(3);
}
impl windows_core::imp::TypeKind for CoreProcessEventsOption {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for CoreProcessEventsOption {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Windows.UI.Core.CoreProcessEventsOption;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::from_slice(b"Windows.UI.Core.CoreProcessEventsOption");
}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct CoreVirtualKeyStates(pub u32);
impl CoreVirtualKeyStates {
    pub const None: Self = Self(0);
    pub const Down: Self = Self(1);
    pub const Locked: Self = Self(2);
}
impl windows_core::imp::TypeKind for CoreVirtualKeyStates {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for CoreVirtualKeyStates {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Windows.UI.Core.CoreVirtualKeyStates;u4)",
    );
    const NAME: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::from_slice(b"Windows.UI.Core.CoreVirtualKeyStates");
}
impl CoreVirtualKeyStates {
    pub const fn contains(&self, other: Self) -> bool {
        self.0 & other.0 == other.0
    }
}
impl core::ops::BitOr for CoreVirtualKeyStates {
    type Output = Self;
    fn bitor(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }
}
impl core::ops::BitAnd for CoreVirtualKeyStates {
    type Output = Self;
    fn bitand(self, other: Self) -> Self {
        Self(self.0 & other.0)
    }
}
impl core::ops::BitOrAssign for CoreVirtualKeyStates {
    fn bitor_assign(&mut self, other: Self) {
        self.0.bitor_assign(other.0);
    }
}
impl core::ops::BitAndAssign for CoreVirtualKeyStates {
    fn bitand_assign(&mut self, other: Self) {
        self.0.bitand_assign(other.0);
    }
}
impl core::ops::Not for CoreVirtualKeyStates {
    type Output = Self;
    fn not(self) -> Self {
        Self(self.0.not())
    }
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CoreWebView2(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    CoreWebView2,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl windows_core::RuntimeType for CoreWebView2 {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, ICoreWebView2>();
}
unsafe impl windows_core::Interface for CoreWebView2 {
    type Vtable = <ICoreWebView2 as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <ICoreWebView2 as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl core::ops::Deref for CoreWebView2 {
    type Target = ICoreWebView2;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
impl windows_core::RuntimeName for CoreWebView2 {
    const NAME: &'static str = "Microsoft.Web.WebView2.Core.CoreWebView2";
}
unsafe impl Send for CoreWebView2 {}
unsafe impl Sync for CoreWebView2 {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CoreWebView2AcceleratorKeyPressedEventArgs(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    CoreWebView2AcceleratorKeyPressedEventArgs,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl windows_core::RuntimeType for CoreWebView2AcceleratorKeyPressedEventArgs {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::for_class::<
        Self,
        ICoreWebView2AcceleratorKeyPressedEventArgs,
    >();
}
unsafe impl windows_core::Interface for CoreWebView2AcceleratorKeyPressedEventArgs {
    type Vtable = <ICoreWebView2AcceleratorKeyPressedEventArgs as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID =
        <ICoreWebView2AcceleratorKeyPressedEventArgs as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl core::ops::Deref for CoreWebView2AcceleratorKeyPressedEventArgs {
    type Target = ICoreWebView2AcceleratorKeyPressedEventArgs;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
impl windows_core::RuntimeName for CoreWebView2AcceleratorKeyPressedEventArgs {
    const NAME: &'static str =
        "Microsoft.Web.WebView2.Core.CoreWebView2AcceleratorKeyPressedEventArgs";
}
unsafe impl Send for CoreWebView2AcceleratorKeyPressedEventArgs {}
unsafe impl Sync for CoreWebView2AcceleratorKeyPressedEventArgs {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CoreWebView2BasicAuthenticationRequestedEventArgs(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    CoreWebView2BasicAuthenticationRequestedEventArgs,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl windows_core::RuntimeType for CoreWebView2BasicAuthenticationRequestedEventArgs {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::for_class::<
        Self,
        ICoreWebView2BasicAuthenticationRequestedEventArgs,
    >();
}
unsafe impl windows_core::Interface for CoreWebView2BasicAuthenticationRequestedEventArgs {
    type Vtable =
        <ICoreWebView2BasicAuthenticationRequestedEventArgs as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID =
        <ICoreWebView2BasicAuthenticationRequestedEventArgs as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl core::ops::Deref for CoreWebView2BasicAuthenticationRequestedEventArgs {
    type Target = ICoreWebView2BasicAuthenticationRequestedEventArgs;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
impl windows_core::RuntimeName for CoreWebView2BasicAuthenticationRequestedEventArgs {
    const NAME: &'static str =
        "Microsoft.Web.WebView2.Core.CoreWebView2BasicAuthenticationRequestedEventArgs";
}
unsafe impl Send for CoreWebView2BasicAuthenticationRequestedEventArgs {}
unsafe impl Sync for CoreWebView2BasicAuthenticationRequestedEventArgs {}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct CoreWebView2BoundsMode(pub i32);
impl CoreWebView2BoundsMode {
    pub const UseRawPixels: Self = Self(0);
    pub const UseRasterizationScale: Self = Self(1);
}
impl windows_core::imp::TypeKind for CoreWebView2BoundsMode {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for CoreWebView2BoundsMode {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.Web.WebView2.Core.CoreWebView2BoundsMode;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.Web.WebView2.Core.CoreWebView2BoundsMode",
    );
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CoreWebView2BrowserProcessExitedEventArgs(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    CoreWebView2BrowserProcessExitedEventArgs,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl windows_core::RuntimeType for CoreWebView2BrowserProcessExitedEventArgs {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::for_class::<
        Self,
        ICoreWebView2BrowserProcessExitedEventArgs,
    >();
}
unsafe impl windows_core::Interface for CoreWebView2BrowserProcessExitedEventArgs {
    type Vtable = <ICoreWebView2BrowserProcessExitedEventArgs as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID =
        <ICoreWebView2BrowserProcessExitedEventArgs as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl core::ops::Deref for CoreWebView2BrowserProcessExitedEventArgs {
    type Target = ICoreWebView2BrowserProcessExitedEventArgs;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
impl windows_core::RuntimeName for CoreWebView2BrowserProcessExitedEventArgs {
    const NAME: &'static str =
        "Microsoft.Web.WebView2.Core.CoreWebView2BrowserProcessExitedEventArgs";
}
unsafe impl Send for CoreWebView2BrowserProcessExitedEventArgs {}
unsafe impl Sync for CoreWebView2BrowserProcessExitedEventArgs {}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct CoreWebView2CapturePreviewImageFormat(pub i32);
impl CoreWebView2CapturePreviewImageFormat {
    pub const Png: Self = Self(0);
    pub const Jpeg: Self = Self(1);
}
impl windows_core::imp::TypeKind for CoreWebView2CapturePreviewImageFormat {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for CoreWebView2CapturePreviewImageFormat {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.Web.WebView2.Core.CoreWebView2CapturePreviewImageFormat;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.Web.WebView2.Core.CoreWebView2CapturePreviewImageFormat",
    );
}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct CoreWebView2ChannelSearchKind(pub i32);
impl CoreWebView2ChannelSearchKind {
    pub const MostStable: Self = Self(0);
    pub const LeastStable: Self = Self(1);
}
impl windows_core::imp::TypeKind for CoreWebView2ChannelSearchKind {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for CoreWebView2ChannelSearchKind {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.Web.WebView2.Core.CoreWebView2ChannelSearchKind;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.Web.WebView2.Core.CoreWebView2ChannelSearchKind",
    );
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CoreWebView2ClientCertificateRequestedEventArgs(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    CoreWebView2ClientCertificateRequestedEventArgs,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl windows_core::RuntimeType for CoreWebView2ClientCertificateRequestedEventArgs {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::for_class::<
        Self,
        ICoreWebView2ClientCertificateRequestedEventArgs,
    >();
}
unsafe impl windows_core::Interface for CoreWebView2ClientCertificateRequestedEventArgs {
    type Vtable =
        <ICoreWebView2ClientCertificateRequestedEventArgs as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID =
        <ICoreWebView2ClientCertificateRequestedEventArgs as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl core::ops::Deref for CoreWebView2ClientCertificateRequestedEventArgs {
    type Target = ICoreWebView2ClientCertificateRequestedEventArgs;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
impl windows_core::RuntimeName for CoreWebView2ClientCertificateRequestedEventArgs {
    const NAME: &'static str =
        "Microsoft.Web.WebView2.Core.CoreWebView2ClientCertificateRequestedEventArgs";
}
unsafe impl Send for CoreWebView2ClientCertificateRequestedEventArgs {}
unsafe impl Sync for CoreWebView2ClientCertificateRequestedEventArgs {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CoreWebView2CompositionController(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    CoreWebView2CompositionController,
    windows_core::IUnknown,
    windows_core::IInspectable
);
windows_core::imp::required_hierarchy!(CoreWebView2CompositionController, CoreWebView2Controller);
impl windows_core::RuntimeType for CoreWebView2CompositionController {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, ICoreWebView2CompositionController>();
}
unsafe impl windows_core::Interface for CoreWebView2CompositionController {
    type Vtable = <ICoreWebView2CompositionController as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID =
        <ICoreWebView2CompositionController as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl core::ops::Deref for CoreWebView2CompositionController {
    type Target = ICoreWebView2CompositionController;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
impl windows_core::RuntimeName for CoreWebView2CompositionController {
    const NAME: &'static str = "Microsoft.Web.WebView2.Core.CoreWebView2CompositionController";
}
unsafe impl Send for CoreWebView2CompositionController {}
unsafe impl Sync for CoreWebView2CompositionController {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CoreWebView2ContentLoadingEventArgs(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    CoreWebView2ContentLoadingEventArgs,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl windows_core::RuntimeType for CoreWebView2ContentLoadingEventArgs {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, ICoreWebView2ContentLoadingEventArgs>();
}
unsafe impl windows_core::Interface for CoreWebView2ContentLoadingEventArgs {
    type Vtable = <ICoreWebView2ContentLoadingEventArgs as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID =
        <ICoreWebView2ContentLoadingEventArgs as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl core::ops::Deref for CoreWebView2ContentLoadingEventArgs {
    type Target = ICoreWebView2ContentLoadingEventArgs;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
impl windows_core::RuntimeName for CoreWebView2ContentLoadingEventArgs {
    const NAME: &'static str = "Microsoft.Web.WebView2.Core.CoreWebView2ContentLoadingEventArgs";
}
unsafe impl Send for CoreWebView2ContentLoadingEventArgs {}
unsafe impl Sync for CoreWebView2ContentLoadingEventArgs {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CoreWebView2ContextMenuItem(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    CoreWebView2ContextMenuItem,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl windows_core::RuntimeType for CoreWebView2ContextMenuItem {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, ICoreWebView2ContextMenuItem>();
}
unsafe impl windows_core::Interface for CoreWebView2ContextMenuItem {
    type Vtable = <ICoreWebView2ContextMenuItem as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <ICoreWebView2ContextMenuItem as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl core::ops::Deref for CoreWebView2ContextMenuItem {
    type Target = ICoreWebView2ContextMenuItem;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
impl windows_core::RuntimeName for CoreWebView2ContextMenuItem {
    const NAME: &'static str = "Microsoft.Web.WebView2.Core.CoreWebView2ContextMenuItem";
}
unsafe impl Send for CoreWebView2ContextMenuItem {}
unsafe impl Sync for CoreWebView2ContextMenuItem {}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct CoreWebView2ContextMenuItemKind(pub i32);
impl CoreWebView2ContextMenuItemKind {
    pub const Command: Self = Self(0);
    pub const CheckBox: Self = Self(1);
    pub const Radio: Self = Self(2);
    pub const Separator: Self = Self(3);
    pub const Submenu: Self = Self(4);
}
impl windows_core::imp::TypeKind for CoreWebView2ContextMenuItemKind {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for CoreWebView2ContextMenuItemKind {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.Web.WebView2.Core.CoreWebView2ContextMenuItemKind;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.Web.WebView2.Core.CoreWebView2ContextMenuItemKind",
    );
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CoreWebView2ContextMenuRequestedEventArgs(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    CoreWebView2ContextMenuRequestedEventArgs,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl windows_core::RuntimeType for CoreWebView2ContextMenuRequestedEventArgs {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::for_class::<
        Self,
        ICoreWebView2ContextMenuRequestedEventArgs,
    >();
}
unsafe impl windows_core::Interface for CoreWebView2ContextMenuRequestedEventArgs {
    type Vtable = <ICoreWebView2ContextMenuRequestedEventArgs as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID =
        <ICoreWebView2ContextMenuRequestedEventArgs as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl core::ops::Deref for CoreWebView2ContextMenuRequestedEventArgs {
    type Target = ICoreWebView2ContextMenuRequestedEventArgs;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
impl windows_core::RuntimeName for CoreWebView2ContextMenuRequestedEventArgs {
    const NAME: &'static str =
        "Microsoft.Web.WebView2.Core.CoreWebView2ContextMenuRequestedEventArgs";
}
unsafe impl Send for CoreWebView2ContextMenuRequestedEventArgs {}
unsafe impl Sync for CoreWebView2ContextMenuRequestedEventArgs {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CoreWebView2Controller(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    CoreWebView2Controller,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl windows_core::RuntimeType for CoreWebView2Controller {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, ICoreWebView2Controller>();
}
unsafe impl windows_core::Interface for CoreWebView2Controller {
    type Vtable = <ICoreWebView2Controller as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <ICoreWebView2Controller as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl core::ops::Deref for CoreWebView2Controller {
    type Target = ICoreWebView2Controller;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
impl windows_core::RuntimeName for CoreWebView2Controller {
    const NAME: &'static str = "Microsoft.Web.WebView2.Core.CoreWebView2Controller";
}
unsafe impl Send for CoreWebView2Controller {}
unsafe impl Sync for CoreWebView2Controller {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CoreWebView2ControllerOptions(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    CoreWebView2ControllerOptions,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl windows_core::RuntimeType for CoreWebView2ControllerOptions {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, ICoreWebView2ControllerOptions>();
}
unsafe impl windows_core::Interface for CoreWebView2ControllerOptions {
    type Vtable = <ICoreWebView2ControllerOptions as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID =
        <ICoreWebView2ControllerOptions as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl core::ops::Deref for CoreWebView2ControllerOptions {
    type Target = ICoreWebView2ControllerOptions;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
impl windows_core::RuntimeName for CoreWebView2ControllerOptions {
    const NAME: &'static str = "Microsoft.Web.WebView2.Core.CoreWebView2ControllerOptions";
}
unsafe impl Send for CoreWebView2ControllerOptions {}
unsafe impl Sync for CoreWebView2ControllerOptions {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CoreWebView2ControllerWindowReference(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    CoreWebView2ControllerWindowReference,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl CoreWebView2ControllerWindowReference {
    pub(crate) fn CreateFromWindowHandle(windowhandle: u64) -> windows_core::Result<Self> {
        Self::ICoreWebView2ControllerWindowReferenceStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).CreateFromWindowHandle)(
                windows_core::Interface::as_raw(this),
                windowhandle,
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        })
    }
    pub(crate) fn CreateFromCoreWindow<P0>(corewindow: P0) -> windows_core::Result<Self>
    where
        P0: windows_core::Param<CoreWindow>,
    {
        Self::ICoreWebView2ControllerWindowReferenceStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).CreateFromCoreWindow)(
                windows_core::Interface::as_raw(this),
                corewindow.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        })
    }
    fn ICoreWebView2ControllerWindowReferenceStatics<
        R,
        F: FnOnce(&ICoreWebView2ControllerWindowReferenceStatics) -> windows_core::Result<R>,
    >(
        callback: F,
    ) -> windows_core::Result<R> {
        static SHARED: windows_core::imp::FactoryCache<
            CoreWebView2ControllerWindowReference,
            ICoreWebView2ControllerWindowReferenceStatics,
        > = windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
}
impl windows_core::RuntimeType for CoreWebView2ControllerWindowReference {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, ICoreWebView2ControllerWindowReference>();
}
unsafe impl windows_core::Interface for CoreWebView2ControllerWindowReference {
    type Vtable = <ICoreWebView2ControllerWindowReference as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID =
        <ICoreWebView2ControllerWindowReference as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl core::ops::Deref for CoreWebView2ControllerWindowReference {
    type Target = ICoreWebView2ControllerWindowReference;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
impl windows_core::RuntimeName for CoreWebView2ControllerWindowReference {
    const NAME: &'static str = "Microsoft.Web.WebView2.Core.CoreWebView2ControllerWindowReference";
}
unsafe impl Send for CoreWebView2ControllerWindowReference {}
unsafe impl Sync for CoreWebView2ControllerWindowReference {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CoreWebView2CookieManager(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    CoreWebView2CookieManager,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl windows_core::RuntimeType for CoreWebView2CookieManager {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, ICoreWebView2CookieManager>();
}
unsafe impl windows_core::Interface for CoreWebView2CookieManager {
    type Vtable = <ICoreWebView2CookieManager as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <ICoreWebView2CookieManager as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl core::ops::Deref for CoreWebView2CookieManager {
    type Target = ICoreWebView2CookieManager;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
impl windows_core::RuntimeName for CoreWebView2CookieManager {
    const NAME: &'static str = "Microsoft.Web.WebView2.Core.CoreWebView2CookieManager";
}
unsafe impl Send for CoreWebView2CookieManager {}
unsafe impl Sync for CoreWebView2CookieManager {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CoreWebView2CrashReport(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    CoreWebView2CrashReport,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl windows_core::RuntimeType for CoreWebView2CrashReport {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, ICoreWebView2CrashReport>();
}
unsafe impl windows_core::Interface for CoreWebView2CrashReport {
    type Vtable = <ICoreWebView2CrashReport as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <ICoreWebView2CrashReport as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl core::ops::Deref for CoreWebView2CrashReport {
    type Target = ICoreWebView2CrashReport;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
impl windows_core::RuntimeName for CoreWebView2CrashReport {
    const NAME: &'static str = "Microsoft.Web.WebView2.Core.CoreWebView2CrashReport";
}
unsafe impl Send for CoreWebView2CrashReport {}
unsafe impl Sync for CoreWebView2CrashReport {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CoreWebView2CustomSchemeRegistration(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    CoreWebView2CustomSchemeRegistration,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl windows_core::RuntimeType for CoreWebView2CustomSchemeRegistration {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, ICoreWebView2CustomSchemeRegistration>();
}
unsafe impl windows_core::Interface for CoreWebView2CustomSchemeRegistration {
    type Vtable = <ICoreWebView2CustomSchemeRegistration as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID =
        <ICoreWebView2CustomSchemeRegistration as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl core::ops::Deref for CoreWebView2CustomSchemeRegistration {
    type Target = ICoreWebView2CustomSchemeRegistration;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
impl windows_core::RuntimeName for CoreWebView2CustomSchemeRegistration {
    const NAME: &'static str = "Microsoft.Web.WebView2.Core.CoreWebView2CustomSchemeRegistration";
}
unsafe impl Send for CoreWebView2CustomSchemeRegistration {}
unsafe impl Sync for CoreWebView2CustomSchemeRegistration {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CoreWebView2DOMContentLoadedEventArgs(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    CoreWebView2DOMContentLoadedEventArgs,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl windows_core::RuntimeType for CoreWebView2DOMContentLoadedEventArgs {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, ICoreWebView2DOMContentLoadedEventArgs>();
}
unsafe impl windows_core::Interface for CoreWebView2DOMContentLoadedEventArgs {
    type Vtable = <ICoreWebView2DOMContentLoadedEventArgs as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID =
        <ICoreWebView2DOMContentLoadedEventArgs as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl core::ops::Deref for CoreWebView2DOMContentLoadedEventArgs {
    type Target = ICoreWebView2DOMContentLoadedEventArgs;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
impl windows_core::RuntimeName for CoreWebView2DOMContentLoadedEventArgs {
    const NAME: &'static str = "Microsoft.Web.WebView2.Core.CoreWebView2DOMContentLoadedEventArgs";
}
unsafe impl Send for CoreWebView2DOMContentLoadedEventArgs {}
unsafe impl Sync for CoreWebView2DOMContentLoadedEventArgs {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CoreWebView2DedicatedWorkerCreatedEventArgs(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    CoreWebView2DedicatedWorkerCreatedEventArgs,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl windows_core::RuntimeType for CoreWebView2DedicatedWorkerCreatedEventArgs {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::for_class::<
        Self,
        ICoreWebView2DedicatedWorkerCreatedEventArgs,
    >();
}
unsafe impl windows_core::Interface for CoreWebView2DedicatedWorkerCreatedEventArgs {
    type Vtable = <ICoreWebView2DedicatedWorkerCreatedEventArgs as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID =
        <ICoreWebView2DedicatedWorkerCreatedEventArgs as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl core::ops::Deref for CoreWebView2DedicatedWorkerCreatedEventArgs {
    type Target = ICoreWebView2DedicatedWorkerCreatedEventArgs;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
impl windows_core::RuntimeName for CoreWebView2DedicatedWorkerCreatedEventArgs {
    const NAME: &'static str =
        "Microsoft.Web.WebView2.Core.CoreWebView2DedicatedWorkerCreatedEventArgs";
}
unsafe impl Send for CoreWebView2DedicatedWorkerCreatedEventArgs {}
unsafe impl Sync for CoreWebView2DedicatedWorkerCreatedEventArgs {}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct CoreWebView2DefaultDownloadDialogCornerAlignment(pub i32);
impl CoreWebView2DefaultDownloadDialogCornerAlignment {
    pub const TopLeft: Self = Self(0);
    pub const TopRight: Self = Self(1);
    pub const BottomLeft: Self = Self(2);
    pub const BottomRight: Self = Self(3);
}
impl windows_core::imp::TypeKind for CoreWebView2DefaultDownloadDialogCornerAlignment {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for CoreWebView2DefaultDownloadDialogCornerAlignment {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.Web.WebView2.Core.CoreWebView2DefaultDownloadDialogCornerAlignment;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.Web.WebView2.Core.CoreWebView2DefaultDownloadDialogCornerAlignment",
    );
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CoreWebView2DevToolsProtocolEventReceiver(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    CoreWebView2DevToolsProtocolEventReceiver,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl windows_core::RuntimeType for CoreWebView2DevToolsProtocolEventReceiver {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::for_class::<
        Self,
        ICoreWebView2DevToolsProtocolEventReceiver,
    >();
}
unsafe impl windows_core::Interface for CoreWebView2DevToolsProtocolEventReceiver {
    type Vtable = <ICoreWebView2DevToolsProtocolEventReceiver as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID =
        <ICoreWebView2DevToolsProtocolEventReceiver as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl core::ops::Deref for CoreWebView2DevToolsProtocolEventReceiver {
    type Target = ICoreWebView2DevToolsProtocolEventReceiver;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
impl windows_core::RuntimeName for CoreWebView2DevToolsProtocolEventReceiver {
    const NAME: &'static str =
        "Microsoft.Web.WebView2.Core.CoreWebView2DevToolsProtocolEventReceiver";
}
unsafe impl Send for CoreWebView2DevToolsProtocolEventReceiver {}
unsafe impl Sync for CoreWebView2DevToolsProtocolEventReceiver {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CoreWebView2DiagnosticMonitor(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    CoreWebView2DiagnosticMonitor,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl windows_core::RuntimeType for CoreWebView2DiagnosticMonitor {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, ICoreWebView2DiagnosticMonitor>();
}
unsafe impl windows_core::Interface for CoreWebView2DiagnosticMonitor {
    type Vtable = <ICoreWebView2DiagnosticMonitor as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID =
        <ICoreWebView2DiagnosticMonitor as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl core::ops::Deref for CoreWebView2DiagnosticMonitor {
    type Target = ICoreWebView2DiagnosticMonitor;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
impl windows_core::RuntimeName for CoreWebView2DiagnosticMonitor {
    const NAME: &'static str = "Microsoft.Web.WebView2.Core.CoreWebView2DiagnosticMonitor";
}
unsafe impl Send for CoreWebView2DiagnosticMonitor {}
unsafe impl Sync for CoreWebView2DiagnosticMonitor {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CoreWebView2DownloadStartingEventArgs(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    CoreWebView2DownloadStartingEventArgs,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl windows_core::RuntimeType for CoreWebView2DownloadStartingEventArgs {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, ICoreWebView2DownloadStartingEventArgs>();
}
unsafe impl windows_core::Interface for CoreWebView2DownloadStartingEventArgs {
    type Vtable = <ICoreWebView2DownloadStartingEventArgs as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID =
        <ICoreWebView2DownloadStartingEventArgs as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl core::ops::Deref for CoreWebView2DownloadStartingEventArgs {
    type Target = ICoreWebView2DownloadStartingEventArgs;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
impl windows_core::RuntimeName for CoreWebView2DownloadStartingEventArgs {
    const NAME: &'static str = "Microsoft.Web.WebView2.Core.CoreWebView2DownloadStartingEventArgs";
}
unsafe impl Send for CoreWebView2DownloadStartingEventArgs {}
unsafe impl Sync for CoreWebView2DownloadStartingEventArgs {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CoreWebView2Environment(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    CoreWebView2Environment,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl CoreWebView2Environment {
    pub(crate) fn CreateAsync() -> windows_core::Result<windows_future::IAsyncOperation<Self>> {
        Self::ICoreWebView2EnvironmentStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).CreateAsync)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        })
    }
    pub(crate) fn CreateWithOptionsAsync<P2>(
        browserexecutablefolder: &str,
        userdatafolder: &str,
        options: P2,
    ) -> windows_core::Result<windows_future::IAsyncOperation<Self>>
    where
        P2: windows_core::Param<CoreWebView2EnvironmentOptions>,
    {
        Self::ICoreWebView2EnvironmentStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).CreateWithOptionsAsync)(
                windows_core::Interface::as_raw(this),
                core::mem::transmute_copy(&windows_core::HSTRING::from(browserexecutablefolder)),
                core::mem::transmute_copy(&windows_core::HSTRING::from(userdatafolder)),
                options.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        })
    }
    pub(crate) fn GetAvailableBrowserVersionString() -> windows_core::Result<String> {
        Self::ICoreWebView2EnvironmentStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).GetAvailableBrowserVersionString)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| {
                let hstring: windows_core::HSTRING = core::mem::transmute(result__);
                hstring.to_string_lossy()
            })
        })
    }
    pub(crate) fn GetAvailableBrowserVersionString2(
        browserexecutablefolder: &str,
    ) -> windows_core::Result<String> {
        Self::ICoreWebView2EnvironmentStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).GetAvailableBrowserVersionString2)(
                windows_core::Interface::as_raw(this),
                core::mem::transmute_copy(&windows_core::HSTRING::from(browserexecutablefolder)),
                &mut result__,
            )
            .map(|| {
                let hstring: windows_core::HSTRING = core::mem::transmute(result__);
                hstring.to_string_lossy()
            })
        })
    }
    pub(crate) fn CompareBrowserVersionString(
        browserversionstring1: &str,
        browserversionstring2: &str,
    ) -> windows_core::Result<i32> {
        Self::ICoreWebView2EnvironmentStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).CompareBrowserVersionString)(
                windows_core::Interface::as_raw(this),
                core::mem::transmute_copy(&windows_core::HSTRING::from(browserversionstring1)),
                core::mem::transmute_copy(&windows_core::HSTRING::from(browserversionstring2)),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    pub(crate) fn GetAvailableBrowserVersionStringWithOptions<P1>(
        browserexecutablefolder: &str,
        options: P1,
    ) -> windows_core::Result<String>
    where
        P1: windows_core::Param<CoreWebView2EnvironmentOptions>,
    {
        Self::ICoreWebView2EnvironmentStatics2(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).GetAvailableBrowserVersionStringWithOptions)(
                windows_core::Interface::as_raw(this),
                core::mem::transmute_copy(&windows_core::HSTRING::from(browserexecutablefolder)),
                options.param().abi(),
                &mut result__,
            )
            .map(|| {
                let hstring: windows_core::HSTRING = core::mem::transmute(result__);
                hstring.to_string_lossy()
            })
        })
    }
    fn ICoreWebView2EnvironmentStatics<
        R,
        F: FnOnce(&ICoreWebView2EnvironmentStatics) -> windows_core::Result<R>,
    >(
        callback: F,
    ) -> windows_core::Result<R> {
        static SHARED: windows_core::imp::FactoryCache<
            CoreWebView2Environment,
            ICoreWebView2EnvironmentStatics,
        > = windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
    fn ICoreWebView2EnvironmentStatics2<
        R,
        F: FnOnce(&ICoreWebView2EnvironmentStatics2) -> windows_core::Result<R>,
    >(
        callback: F,
    ) -> windows_core::Result<R> {
        static SHARED: windows_core::imp::FactoryCache<
            CoreWebView2Environment,
            ICoreWebView2EnvironmentStatics2,
        > = windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
}
impl windows_core::RuntimeType for CoreWebView2Environment {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, ICoreWebView2Environment>();
}
unsafe impl windows_core::Interface for CoreWebView2Environment {
    type Vtable = <ICoreWebView2Environment as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <ICoreWebView2Environment as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl core::ops::Deref for CoreWebView2Environment {
    type Target = ICoreWebView2Environment;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
impl windows_core::RuntimeName for CoreWebView2Environment {
    const NAME: &'static str = "Microsoft.Web.WebView2.Core.CoreWebView2Environment";
}
unsafe impl Send for CoreWebView2Environment {}
unsafe impl Sync for CoreWebView2Environment {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CoreWebView2EnvironmentOptions(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    CoreWebView2EnvironmentOptions,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl CoreWebView2EnvironmentOptions {
    pub(crate) fn new() -> windows_core::Result<Self> {
        Self::IActivationFactory(|f| f.ActivateInstance::<Self>())
    }
    fn IActivationFactory<
        R,
        F: FnOnce(&windows_core::imp::IGenericFactory) -> windows_core::Result<R>,
    >(
        callback: F,
    ) -> windows_core::Result<R> {
        static SHARED: windows_core::imp::FactoryCache<
            CoreWebView2EnvironmentOptions,
            windows_core::imp::IGenericFactory,
        > = windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
}
impl windows_core::RuntimeType for CoreWebView2EnvironmentOptions {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, ICoreWebView2EnvironmentOptions>();
}
unsafe impl windows_core::Interface for CoreWebView2EnvironmentOptions {
    type Vtable = <ICoreWebView2EnvironmentOptions as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID =
        <ICoreWebView2EnvironmentOptions as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl core::ops::Deref for CoreWebView2EnvironmentOptions {
    type Target = ICoreWebView2EnvironmentOptions;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
impl windows_core::RuntimeName for CoreWebView2EnvironmentOptions {
    const NAME: &'static str = "Microsoft.Web.WebView2.Core.CoreWebView2EnvironmentOptions";
}
unsafe impl Send for CoreWebView2EnvironmentOptions {}
unsafe impl Sync for CoreWebView2EnvironmentOptions {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CoreWebView2ExecuteScriptResult(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    CoreWebView2ExecuteScriptResult,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl windows_core::RuntimeType for CoreWebView2ExecuteScriptResult {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, ICoreWebView2ExecuteScriptResult>();
}
unsafe impl windows_core::Interface for CoreWebView2ExecuteScriptResult {
    type Vtable = <ICoreWebView2ExecuteScriptResult as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID =
        <ICoreWebView2ExecuteScriptResult as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl core::ops::Deref for CoreWebView2ExecuteScriptResult {
    type Target = ICoreWebView2ExecuteScriptResult;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
impl windows_core::RuntimeName for CoreWebView2ExecuteScriptResult {
    const NAME: &'static str = "Microsoft.Web.WebView2.Core.CoreWebView2ExecuteScriptResult";
}
unsafe impl Send for CoreWebView2ExecuteScriptResult {}
unsafe impl Sync for CoreWebView2ExecuteScriptResult {}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct CoreWebView2FaviconImageFormat(pub i32);
impl CoreWebView2FaviconImageFormat {
    pub const Png: Self = Self(0);
    pub const Jpeg: Self = Self(1);
}
impl windows_core::imp::TypeKind for CoreWebView2FaviconImageFormat {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for CoreWebView2FaviconImageFormat {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.Web.WebView2.Core.CoreWebView2FaviconImageFormat;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.Web.WebView2.Core.CoreWebView2FaviconImageFormat",
    );
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CoreWebView2FileSystemHandle(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    CoreWebView2FileSystemHandle,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl windows_core::RuntimeType for CoreWebView2FileSystemHandle {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, ICoreWebView2FileSystemHandle>();
}
unsafe impl windows_core::Interface for CoreWebView2FileSystemHandle {
    type Vtable = <ICoreWebView2FileSystemHandle as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <ICoreWebView2FileSystemHandle as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl core::ops::Deref for CoreWebView2FileSystemHandle {
    type Target = ICoreWebView2FileSystemHandle;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
impl windows_core::RuntimeName for CoreWebView2FileSystemHandle {
    const NAME: &'static str = "Microsoft.Web.WebView2.Core.CoreWebView2FileSystemHandle";
}
unsafe impl Send for CoreWebView2FileSystemHandle {}
unsafe impl Sync for CoreWebView2FileSystemHandle {}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct CoreWebView2FileSystemHandlePermission(pub i32);
impl CoreWebView2FileSystemHandlePermission {
    pub const ReadOnly: Self = Self(0);
    pub const ReadWrite: Self = Self(1);
}
impl windows_core::imp::TypeKind for CoreWebView2FileSystemHandlePermission {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for CoreWebView2FileSystemHandlePermission {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.Web.WebView2.Core.CoreWebView2FileSystemHandlePermission;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.Web.WebView2.Core.CoreWebView2FileSystemHandlePermission",
    );
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CoreWebView2Find(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    CoreWebView2Find,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl windows_core::RuntimeType for CoreWebView2Find {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, ICoreWebView2Find>();
}
unsafe impl windows_core::Interface for CoreWebView2Find {
    type Vtable = <ICoreWebView2Find as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <ICoreWebView2Find as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl core::ops::Deref for CoreWebView2Find {
    type Target = ICoreWebView2Find;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
impl windows_core::RuntimeName for CoreWebView2Find {
    const NAME: &'static str = "Microsoft.Web.WebView2.Core.CoreWebView2Find";
}
unsafe impl Send for CoreWebView2Find {}
unsafe impl Sync for CoreWebView2Find {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CoreWebView2FindOptions(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    CoreWebView2FindOptions,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl windows_core::RuntimeType for CoreWebView2FindOptions {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, ICoreWebView2FindOptions>();
}
unsafe impl windows_core::Interface for CoreWebView2FindOptions {
    type Vtable = <ICoreWebView2FindOptions as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <ICoreWebView2FindOptions as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl core::ops::Deref for CoreWebView2FindOptions {
    type Target = ICoreWebView2FindOptions;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
impl windows_core::RuntimeName for CoreWebView2FindOptions {
    const NAME: &'static str = "Microsoft.Web.WebView2.Core.CoreWebView2FindOptions";
}
unsafe impl Send for CoreWebView2FindOptions {}
unsafe impl Sync for CoreWebView2FindOptions {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CoreWebView2FrameCreatedEventArgs(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    CoreWebView2FrameCreatedEventArgs,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl windows_core::RuntimeType for CoreWebView2FrameCreatedEventArgs {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, ICoreWebView2FrameCreatedEventArgs>();
}
unsafe impl windows_core::Interface for CoreWebView2FrameCreatedEventArgs {
    type Vtable = <ICoreWebView2FrameCreatedEventArgs as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID =
        <ICoreWebView2FrameCreatedEventArgs as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl core::ops::Deref for CoreWebView2FrameCreatedEventArgs {
    type Target = ICoreWebView2FrameCreatedEventArgs;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
impl windows_core::RuntimeName for CoreWebView2FrameCreatedEventArgs {
    const NAME: &'static str = "Microsoft.Web.WebView2.Core.CoreWebView2FrameCreatedEventArgs";
}
unsafe impl Send for CoreWebView2FrameCreatedEventArgs {}
unsafe impl Sync for CoreWebView2FrameCreatedEventArgs {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CoreWebView2FrameInfo(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    CoreWebView2FrameInfo,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl windows_core::RuntimeType for CoreWebView2FrameInfo {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, ICoreWebView2FrameInfo>();
}
unsafe impl windows_core::Interface for CoreWebView2FrameInfo {
    type Vtable = <ICoreWebView2FrameInfo as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <ICoreWebView2FrameInfo as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl core::ops::Deref for CoreWebView2FrameInfo {
    type Target = ICoreWebView2FrameInfo;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
impl windows_core::RuntimeName for CoreWebView2FrameInfo {
    const NAME: &'static str = "Microsoft.Web.WebView2.Core.CoreWebView2FrameInfo";
}
unsafe impl Send for CoreWebView2FrameInfo {}
unsafe impl Sync for CoreWebView2FrameInfo {}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct CoreWebView2HostResourceAccessKind(pub i32);
impl CoreWebView2HostResourceAccessKind {
    pub const Deny: Self = Self(0);
    pub const Allow: Self = Self(1);
    pub const DenyCors: Self = Self(2);
}
impl windows_core::imp::TypeKind for CoreWebView2HostResourceAccessKind {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for CoreWebView2HostResourceAccessKind {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.Web.WebView2.Core.CoreWebView2HostResourceAccessKind;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.Web.WebView2.Core.CoreWebView2HostResourceAccessKind",
    );
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CoreWebView2LaunchingExternalUriSchemeEventArgs(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    CoreWebView2LaunchingExternalUriSchemeEventArgs,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl windows_core::RuntimeType for CoreWebView2LaunchingExternalUriSchemeEventArgs {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::for_class::<
        Self,
        ICoreWebView2LaunchingExternalUriSchemeEventArgs,
    >();
}
unsafe impl windows_core::Interface for CoreWebView2LaunchingExternalUriSchemeEventArgs {
    type Vtable =
        <ICoreWebView2LaunchingExternalUriSchemeEventArgs as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID =
        <ICoreWebView2LaunchingExternalUriSchemeEventArgs as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl core::ops::Deref for CoreWebView2LaunchingExternalUriSchemeEventArgs {
    type Target = ICoreWebView2LaunchingExternalUriSchemeEventArgs;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
impl windows_core::RuntimeName for CoreWebView2LaunchingExternalUriSchemeEventArgs {
    const NAME: &'static str =
        "Microsoft.Web.WebView2.Core.CoreWebView2LaunchingExternalUriSchemeEventArgs";
}
unsafe impl Send for CoreWebView2LaunchingExternalUriSchemeEventArgs {}
unsafe impl Sync for CoreWebView2LaunchingExternalUriSchemeEventArgs {}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct CoreWebView2MemoryUsageTargetLevel(pub i32);
impl CoreWebView2MemoryUsageTargetLevel {
    pub const Normal: Self = Self(0);
    pub const Low: Self = Self(1);
}
impl windows_core::imp::TypeKind for CoreWebView2MemoryUsageTargetLevel {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for CoreWebView2MemoryUsageTargetLevel {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.Web.WebView2.Core.CoreWebView2MemoryUsageTargetLevel;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.Web.WebView2.Core.CoreWebView2MemoryUsageTargetLevel",
    );
}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct CoreWebView2MoveFocusReason(pub i32);
impl CoreWebView2MoveFocusReason {
    pub const Programmatic: Self = Self(0);
    pub const Next: Self = Self(1);
    pub const Previous: Self = Self(2);
}
impl windows_core::imp::TypeKind for CoreWebView2MoveFocusReason {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for CoreWebView2MoveFocusReason {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.Web.WebView2.Core.CoreWebView2MoveFocusReason;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.Web.WebView2.Core.CoreWebView2MoveFocusReason",
    );
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CoreWebView2MoveFocusRequestedEventArgs(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    CoreWebView2MoveFocusRequestedEventArgs,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl windows_core::RuntimeType for CoreWebView2MoveFocusRequestedEventArgs {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::for_class::<
        Self,
        ICoreWebView2MoveFocusRequestedEventArgs,
    >();
}
unsafe impl windows_core::Interface for CoreWebView2MoveFocusRequestedEventArgs {
    type Vtable = <ICoreWebView2MoveFocusRequestedEventArgs as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID =
        <ICoreWebView2MoveFocusRequestedEventArgs as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl core::ops::Deref for CoreWebView2MoveFocusRequestedEventArgs {
    type Target = ICoreWebView2MoveFocusRequestedEventArgs;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
impl windows_core::RuntimeName for CoreWebView2MoveFocusRequestedEventArgs {
    const NAME: &'static str =
        "Microsoft.Web.WebView2.Core.CoreWebView2MoveFocusRequestedEventArgs";
}
unsafe impl Send for CoreWebView2MoveFocusRequestedEventArgs {}
unsafe impl Sync for CoreWebView2MoveFocusRequestedEventArgs {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CoreWebView2NavigationCompletedEventArgs(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    CoreWebView2NavigationCompletedEventArgs,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl windows_core::RuntimeType for CoreWebView2NavigationCompletedEventArgs {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::for_class::<
        Self,
        ICoreWebView2NavigationCompletedEventArgs,
    >();
}
unsafe impl windows_core::Interface for CoreWebView2NavigationCompletedEventArgs {
    type Vtable = <ICoreWebView2NavigationCompletedEventArgs as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID =
        <ICoreWebView2NavigationCompletedEventArgs as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl core::ops::Deref for CoreWebView2NavigationCompletedEventArgs {
    type Target = ICoreWebView2NavigationCompletedEventArgs;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
impl windows_core::RuntimeName for CoreWebView2NavigationCompletedEventArgs {
    const NAME: &'static str =
        "Microsoft.Web.WebView2.Core.CoreWebView2NavigationCompletedEventArgs";
}
unsafe impl Send for CoreWebView2NavigationCompletedEventArgs {}
unsafe impl Sync for CoreWebView2NavigationCompletedEventArgs {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CoreWebView2NavigationStartingEventArgs(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    CoreWebView2NavigationStartingEventArgs,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl windows_core::RuntimeType for CoreWebView2NavigationStartingEventArgs {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::for_class::<
        Self,
        ICoreWebView2NavigationStartingEventArgs,
    >();
}
unsafe impl windows_core::Interface for CoreWebView2NavigationStartingEventArgs {
    type Vtable = <ICoreWebView2NavigationStartingEventArgs as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID =
        <ICoreWebView2NavigationStartingEventArgs as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl core::ops::Deref for CoreWebView2NavigationStartingEventArgs {
    type Target = ICoreWebView2NavigationStartingEventArgs;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
impl windows_core::RuntimeName for CoreWebView2NavigationStartingEventArgs {
    const NAME: &'static str =
        "Microsoft.Web.WebView2.Core.CoreWebView2NavigationStartingEventArgs";
}
unsafe impl Send for CoreWebView2NavigationStartingEventArgs {}
unsafe impl Sync for CoreWebView2NavigationStartingEventArgs {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CoreWebView2NewWindowRequestedEventArgs(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    CoreWebView2NewWindowRequestedEventArgs,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl windows_core::RuntimeType for CoreWebView2NewWindowRequestedEventArgs {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::for_class::<
        Self,
        ICoreWebView2NewWindowRequestedEventArgs,
    >();
}
unsafe impl windows_core::Interface for CoreWebView2NewWindowRequestedEventArgs {
    type Vtable = <ICoreWebView2NewWindowRequestedEventArgs as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID =
        <ICoreWebView2NewWindowRequestedEventArgs as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl core::ops::Deref for CoreWebView2NewWindowRequestedEventArgs {
    type Target = ICoreWebView2NewWindowRequestedEventArgs;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
impl windows_core::RuntimeName for CoreWebView2NewWindowRequestedEventArgs {
    const NAME: &'static str =
        "Microsoft.Web.WebView2.Core.CoreWebView2NewWindowRequestedEventArgs";
}
unsafe impl Send for CoreWebView2NewWindowRequestedEventArgs {}
unsafe impl Sync for CoreWebView2NewWindowRequestedEventArgs {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CoreWebView2NotificationReceivedEventArgs(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    CoreWebView2NotificationReceivedEventArgs,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl windows_core::RuntimeType for CoreWebView2NotificationReceivedEventArgs {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::for_class::<
        Self,
        ICoreWebView2NotificationReceivedEventArgs,
    >();
}
unsafe impl windows_core::Interface for CoreWebView2NotificationReceivedEventArgs {
    type Vtable = <ICoreWebView2NotificationReceivedEventArgs as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID =
        <ICoreWebView2NotificationReceivedEventArgs as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl core::ops::Deref for CoreWebView2NotificationReceivedEventArgs {
    type Target = ICoreWebView2NotificationReceivedEventArgs;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
impl windows_core::RuntimeName for CoreWebView2NotificationReceivedEventArgs {
    const NAME: &'static str =
        "Microsoft.Web.WebView2.Core.CoreWebView2NotificationReceivedEventArgs";
}
unsafe impl Send for CoreWebView2NotificationReceivedEventArgs {}
unsafe impl Sync for CoreWebView2NotificationReceivedEventArgs {}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct CoreWebView2PdfToolbarItems(pub u32);
impl CoreWebView2PdfToolbarItems {
    pub const None: Self = Self(0);
    pub const Save: Self = Self(1);
    pub const Print: Self = Self(2);
    pub const SaveAs: Self = Self(4);
    pub const ZoomIn: Self = Self(8);
    pub const ZoomOut: Self = Self(16);
    pub const Rotate: Self = Self(32);
    pub const FitPage: Self = Self(64);
    pub const PageLayout: Self = Self(128);
    pub const Bookmarks: Self = Self(256);
    pub const PageSelector: Self = Self(512);
    pub const Search: Self = Self(1024);
    pub const FullScreen: Self = Self(2048);
    pub const MoreSettings: Self = Self(4096);
}
impl windows_core::imp::TypeKind for CoreWebView2PdfToolbarItems {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for CoreWebView2PdfToolbarItems {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.Web.WebView2.Core.CoreWebView2PdfToolbarItems;u4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.Web.WebView2.Core.CoreWebView2PdfToolbarItems",
    );
}
impl CoreWebView2PdfToolbarItems {
    pub const fn contains(&self, other: Self) -> bool {
        self.0 & other.0 == other.0
    }
}
impl core::ops::BitOr for CoreWebView2PdfToolbarItems {
    type Output = Self;
    fn bitor(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }
}
impl core::ops::BitAnd for CoreWebView2PdfToolbarItems {
    type Output = Self;
    fn bitand(self, other: Self) -> Self {
        Self(self.0 & other.0)
    }
}
impl core::ops::BitOrAssign for CoreWebView2PdfToolbarItems {
    fn bitor_assign(&mut self, other: Self) {
        self.0.bitor_assign(other.0);
    }
}
impl core::ops::BitAndAssign for CoreWebView2PdfToolbarItems {
    fn bitand_assign(&mut self, other: Self) {
        self.0.bitand_assign(other.0);
    }
}
impl core::ops::Not for CoreWebView2PdfToolbarItems {
    type Output = Self;
    fn not(self) -> Self {
        Self(self.0.not())
    }
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CoreWebView2PermissionRequestedEventArgs(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    CoreWebView2PermissionRequestedEventArgs,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl windows_core::RuntimeType for CoreWebView2PermissionRequestedEventArgs {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::for_class::<
        Self,
        ICoreWebView2PermissionRequestedEventArgs,
    >();
}
unsafe impl windows_core::Interface for CoreWebView2PermissionRequestedEventArgs {
    type Vtable = <ICoreWebView2PermissionRequestedEventArgs as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID =
        <ICoreWebView2PermissionRequestedEventArgs as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl core::ops::Deref for CoreWebView2PermissionRequestedEventArgs {
    type Target = ICoreWebView2PermissionRequestedEventArgs;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
impl windows_core::RuntimeName for CoreWebView2PermissionRequestedEventArgs {
    const NAME: &'static str =
        "Microsoft.Web.WebView2.Core.CoreWebView2PermissionRequestedEventArgs";
}
unsafe impl Send for CoreWebView2PermissionRequestedEventArgs {}
unsafe impl Sync for CoreWebView2PermissionRequestedEventArgs {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CoreWebView2PointerInfo(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    CoreWebView2PointerInfo,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl windows_core::RuntimeType for CoreWebView2PointerInfo {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, ICoreWebView2PointerInfo>();
}
unsafe impl windows_core::Interface for CoreWebView2PointerInfo {
    type Vtable = <ICoreWebView2PointerInfo as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <ICoreWebView2PointerInfo as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl core::ops::Deref for CoreWebView2PointerInfo {
    type Target = ICoreWebView2PointerInfo;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
impl windows_core::RuntimeName for CoreWebView2PointerInfo {
    const NAME: &'static str = "Microsoft.Web.WebView2.Core.CoreWebView2PointerInfo";
}
unsafe impl Send for CoreWebView2PointerInfo {}
unsafe impl Sync for CoreWebView2PointerInfo {}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct CoreWebView2PrintDialogKind(pub i32);
impl CoreWebView2PrintDialogKind {
    pub const Browser: Self = Self(0);
    pub const System: Self = Self(1);
}
impl windows_core::imp::TypeKind for CoreWebView2PrintDialogKind {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for CoreWebView2PrintDialogKind {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.Web.WebView2.Core.CoreWebView2PrintDialogKind;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.Web.WebView2.Core.CoreWebView2PrintDialogKind",
    );
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CoreWebView2PrintSettings(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    CoreWebView2PrintSettings,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl windows_core::RuntimeType for CoreWebView2PrintSettings {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, ICoreWebView2PrintSettings>();
}
unsafe impl windows_core::Interface for CoreWebView2PrintSettings {
    type Vtable = <ICoreWebView2PrintSettings as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <ICoreWebView2PrintSettings as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl core::ops::Deref for CoreWebView2PrintSettings {
    type Target = ICoreWebView2PrintSettings;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
impl windows_core::RuntimeName for CoreWebView2PrintSettings {
    const NAME: &'static str = "Microsoft.Web.WebView2.Core.CoreWebView2PrintSettings";
}
unsafe impl Send for CoreWebView2PrintSettings {}
unsafe impl Sync for CoreWebView2PrintSettings {}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct CoreWebView2PrintStatus(pub i32);
impl CoreWebView2PrintStatus {
    pub const Succeeded: Self = Self(0);
    pub const PrinterUnavailable: Self = Self(1);
    pub const OtherError: Self = Self(2);
}
impl windows_core::imp::TypeKind for CoreWebView2PrintStatus {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for CoreWebView2PrintStatus {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.Web.WebView2.Core.CoreWebView2PrintStatus;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.Web.WebView2.Core.CoreWebView2PrintStatus",
    );
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CoreWebView2ProcessExtendedInfo(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    CoreWebView2ProcessExtendedInfo,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl windows_core::RuntimeType for CoreWebView2ProcessExtendedInfo {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, ICoreWebView2ProcessExtendedInfo>();
}
unsafe impl windows_core::Interface for CoreWebView2ProcessExtendedInfo {
    type Vtable = <ICoreWebView2ProcessExtendedInfo as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID =
        <ICoreWebView2ProcessExtendedInfo as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl core::ops::Deref for CoreWebView2ProcessExtendedInfo {
    type Target = ICoreWebView2ProcessExtendedInfo;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
impl windows_core::RuntimeName for CoreWebView2ProcessExtendedInfo {
    const NAME: &'static str = "Microsoft.Web.WebView2.Core.CoreWebView2ProcessExtendedInfo";
}
unsafe impl Send for CoreWebView2ProcessExtendedInfo {}
unsafe impl Sync for CoreWebView2ProcessExtendedInfo {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CoreWebView2ProcessFailedEventArgs(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    CoreWebView2ProcessFailedEventArgs,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl windows_core::RuntimeType for CoreWebView2ProcessFailedEventArgs {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, ICoreWebView2ProcessFailedEventArgs>();
}
unsafe impl windows_core::Interface for CoreWebView2ProcessFailedEventArgs {
    type Vtable = <ICoreWebView2ProcessFailedEventArgs as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID =
        <ICoreWebView2ProcessFailedEventArgs as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl core::ops::Deref for CoreWebView2ProcessFailedEventArgs {
    type Target = ICoreWebView2ProcessFailedEventArgs;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
impl windows_core::RuntimeName for CoreWebView2ProcessFailedEventArgs {
    const NAME: &'static str = "Microsoft.Web.WebView2.Core.CoreWebView2ProcessFailedEventArgs";
}
unsafe impl Send for CoreWebView2ProcessFailedEventArgs {}
unsafe impl Sync for CoreWebView2ProcessFailedEventArgs {}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct CoreWebView2ProcessFailedKind(pub i32);
impl CoreWebView2ProcessFailedKind {
    pub const BrowserProcessExited: Self = Self(0);
    pub const RenderProcessExited: Self = Self(1);
    pub const RenderProcessUnresponsive: Self = Self(2);
    pub const FrameRenderProcessExited: Self = Self(3);
    pub const UtilityProcessExited: Self = Self(4);
    pub const SandboxHelperProcessExited: Self = Self(5);
    pub const GpuProcessExited: Self = Self(6);
    pub const PpapiPluginProcessExited: Self = Self(7);
    pub const PpapiBrokerProcessExited: Self = Self(8);
    pub const UnknownProcessExited: Self = Self(9);
}
impl windows_core::imp::TypeKind for CoreWebView2ProcessFailedKind {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for CoreWebView2ProcessFailedKind {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.Web.WebView2.Core.CoreWebView2ProcessFailedKind;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.Web.WebView2.Core.CoreWebView2ProcessFailedKind",
    );
}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct CoreWebView2ProcessFailedReason(pub i32);
impl CoreWebView2ProcessFailedReason {
    pub const Unexpected: Self = Self(0);
    pub const Unresponsive: Self = Self(1);
    pub const Terminated: Self = Self(2);
    pub const Crashed: Self = Self(3);
    pub const LaunchFailed: Self = Self(4);
    pub const OutOfMemory: Self = Self(5);
    pub const ProfileDeleted: Self = Self(6);
    pub const NormalExit: Self = Self(7);
    pub const AbnormalExit: Self = Self(8);
    pub const IntegrityFailure: Self = Self(9);
}
impl windows_core::imp::TypeKind for CoreWebView2ProcessFailedReason {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for CoreWebView2ProcessFailedReason {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.Web.WebView2.Core.CoreWebView2ProcessFailedReason;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.Web.WebView2.Core.CoreWebView2ProcessFailedReason",
    );
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CoreWebView2ProcessInfo(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    CoreWebView2ProcessInfo,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl windows_core::RuntimeType for CoreWebView2ProcessInfo {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, ICoreWebView2ProcessInfo>();
}
unsafe impl windows_core::Interface for CoreWebView2ProcessInfo {
    type Vtable = <ICoreWebView2ProcessInfo as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <ICoreWebView2ProcessInfo as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl core::ops::Deref for CoreWebView2ProcessInfo {
    type Target = ICoreWebView2ProcessInfo;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
impl windows_core::RuntimeName for CoreWebView2ProcessInfo {
    const NAME: &'static str = "Microsoft.Web.WebView2.Core.CoreWebView2ProcessInfo";
}
unsafe impl Send for CoreWebView2ProcessInfo {}
unsafe impl Sync for CoreWebView2ProcessInfo {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CoreWebView2Profile(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    CoreWebView2Profile,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl windows_core::RuntimeType for CoreWebView2Profile {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, ICoreWebView2Profile>();
}
unsafe impl windows_core::Interface for CoreWebView2Profile {
    type Vtable = <ICoreWebView2Profile as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <ICoreWebView2Profile as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl core::ops::Deref for CoreWebView2Profile {
    type Target = ICoreWebView2Profile;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
impl windows_core::RuntimeName for CoreWebView2Profile {
    const NAME: &'static str = "Microsoft.Web.WebView2.Core.CoreWebView2Profile";
}
unsafe impl Send for CoreWebView2Profile {}
unsafe impl Sync for CoreWebView2Profile {}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct CoreWebView2ReleaseChannels(pub u32);
impl CoreWebView2ReleaseChannels {
    pub const None: Self = Self(0);
    pub const Stable: Self = Self(1);
    pub const Beta: Self = Self(2);
    pub const Dev: Self = Self(4);
    pub const Canary: Self = Self(8);
}
impl windows_core::imp::TypeKind for CoreWebView2ReleaseChannels {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for CoreWebView2ReleaseChannels {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.Web.WebView2.Core.CoreWebView2ReleaseChannels;u4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.Web.WebView2.Core.CoreWebView2ReleaseChannels",
    );
}
impl CoreWebView2ReleaseChannels {
    pub const fn contains(&self, other: Self) -> bool {
        self.0 & other.0 == other.0
    }
}
impl core::ops::BitOr for CoreWebView2ReleaseChannels {
    type Output = Self;
    fn bitor(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }
}
impl core::ops::BitAnd for CoreWebView2ReleaseChannels {
    type Output = Self;
    fn bitand(self, other: Self) -> Self {
        Self(self.0 & other.0)
    }
}
impl core::ops::BitOrAssign for CoreWebView2ReleaseChannels {
    fn bitor_assign(&mut self, other: Self) {
        self.0.bitor_assign(other.0);
    }
}
impl core::ops::BitAndAssign for CoreWebView2ReleaseChannels {
    fn bitand_assign(&mut self, other: Self) {
        self.0.bitand_assign(other.0);
    }
}
impl core::ops::Not for CoreWebView2ReleaseChannels {
    type Output = Self;
    fn not(self) -> Self {
        Self(self.0.not())
    }
}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct CoreWebView2SaveAsUIResult(pub i32);
impl CoreWebView2SaveAsUIResult {
    pub const Success: Self = Self(0);
    pub const InvalidPath: Self = Self(1);
    pub const FileAlreadyExists: Self = Self(2);
    pub const KindNotSupported: Self = Self(3);
    pub const Cancelled: Self = Self(4);
}
impl windows_core::imp::TypeKind for CoreWebView2SaveAsUIResult {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for CoreWebView2SaveAsUIResult {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.Web.WebView2.Core.CoreWebView2SaveAsUIResult;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.Web.WebView2.Core.CoreWebView2SaveAsUIResult",
    );
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CoreWebView2SaveAsUIShowingEventArgs(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    CoreWebView2SaveAsUIShowingEventArgs,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl windows_core::RuntimeType for CoreWebView2SaveAsUIShowingEventArgs {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, ICoreWebView2SaveAsUIShowingEventArgs>();
}
unsafe impl windows_core::Interface for CoreWebView2SaveAsUIShowingEventArgs {
    type Vtable = <ICoreWebView2SaveAsUIShowingEventArgs as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID =
        <ICoreWebView2SaveAsUIShowingEventArgs as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl core::ops::Deref for CoreWebView2SaveAsUIShowingEventArgs {
    type Target = ICoreWebView2SaveAsUIShowingEventArgs;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
impl windows_core::RuntimeName for CoreWebView2SaveAsUIShowingEventArgs {
    const NAME: &'static str = "Microsoft.Web.WebView2.Core.CoreWebView2SaveAsUIShowingEventArgs";
}
unsafe impl Send for CoreWebView2SaveAsUIShowingEventArgs {}
unsafe impl Sync for CoreWebView2SaveAsUIShowingEventArgs {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CoreWebView2SaveFileSecurityCheckStartingEventArgs(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    CoreWebView2SaveFileSecurityCheckStartingEventArgs,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl windows_core::RuntimeType for CoreWebView2SaveFileSecurityCheckStartingEventArgs {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::for_class::<
        Self,
        ICoreWebView2SaveFileSecurityCheckStartingEventArgs,
    >();
}
unsafe impl windows_core::Interface for CoreWebView2SaveFileSecurityCheckStartingEventArgs {
    type Vtable =
        <ICoreWebView2SaveFileSecurityCheckStartingEventArgs as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID =
        <ICoreWebView2SaveFileSecurityCheckStartingEventArgs as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl core::ops::Deref for CoreWebView2SaveFileSecurityCheckStartingEventArgs {
    type Target = ICoreWebView2SaveFileSecurityCheckStartingEventArgs;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
impl windows_core::RuntimeName for CoreWebView2SaveFileSecurityCheckStartingEventArgs {
    const NAME: &'static str =
        "Microsoft.Web.WebView2.Core.CoreWebView2SaveFileSecurityCheckStartingEventArgs";
}
unsafe impl Send for CoreWebView2SaveFileSecurityCheckStartingEventArgs {}
unsafe impl Sync for CoreWebView2SaveFileSecurityCheckStartingEventArgs {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CoreWebView2ScreenCaptureStartingEventArgs(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    CoreWebView2ScreenCaptureStartingEventArgs,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl windows_core::RuntimeType for CoreWebView2ScreenCaptureStartingEventArgs {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::for_class::<
        Self,
        ICoreWebView2ScreenCaptureStartingEventArgs,
    >();
}
unsafe impl windows_core::Interface for CoreWebView2ScreenCaptureStartingEventArgs {
    type Vtable = <ICoreWebView2ScreenCaptureStartingEventArgs as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID =
        <ICoreWebView2ScreenCaptureStartingEventArgs as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl core::ops::Deref for CoreWebView2ScreenCaptureStartingEventArgs {
    type Target = ICoreWebView2ScreenCaptureStartingEventArgs;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
impl windows_core::RuntimeName for CoreWebView2ScreenCaptureStartingEventArgs {
    const NAME: &'static str =
        "Microsoft.Web.WebView2.Core.CoreWebView2ScreenCaptureStartingEventArgs";
}
unsafe impl Send for CoreWebView2ScreenCaptureStartingEventArgs {}
unsafe impl Sync for CoreWebView2ScreenCaptureStartingEventArgs {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CoreWebView2ScriptDialogOpeningEventArgs(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    CoreWebView2ScriptDialogOpeningEventArgs,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl windows_core::RuntimeType for CoreWebView2ScriptDialogOpeningEventArgs {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::for_class::<
        Self,
        ICoreWebView2ScriptDialogOpeningEventArgs,
    >();
}
unsafe impl windows_core::Interface for CoreWebView2ScriptDialogOpeningEventArgs {
    type Vtable = <ICoreWebView2ScriptDialogOpeningEventArgs as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID =
        <ICoreWebView2ScriptDialogOpeningEventArgs as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl core::ops::Deref for CoreWebView2ScriptDialogOpeningEventArgs {
    type Target = ICoreWebView2ScriptDialogOpeningEventArgs;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
impl windows_core::RuntimeName for CoreWebView2ScriptDialogOpeningEventArgs {
    const NAME: &'static str =
        "Microsoft.Web.WebView2.Core.CoreWebView2ScriptDialogOpeningEventArgs";
}
unsafe impl Send for CoreWebView2ScriptDialogOpeningEventArgs {}
unsafe impl Sync for CoreWebView2ScriptDialogOpeningEventArgs {}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct CoreWebView2ScrollbarStyle(pub i32);
impl CoreWebView2ScrollbarStyle {
    pub const Default: Self = Self(0);
    pub const FluentOverlay: Self = Self(1);
}
impl windows_core::imp::TypeKind for CoreWebView2ScrollbarStyle {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for CoreWebView2ScrollbarStyle {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.Web.WebView2.Core.CoreWebView2ScrollbarStyle;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.Web.WebView2.Core.CoreWebView2ScrollbarStyle",
    );
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CoreWebView2ServerCertificateErrorDetectedEventArgs(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    CoreWebView2ServerCertificateErrorDetectedEventArgs,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl windows_core::RuntimeType for CoreWebView2ServerCertificateErrorDetectedEventArgs {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::for_class::<
        Self,
        ICoreWebView2ServerCertificateErrorDetectedEventArgs,
    >();
}
unsafe impl windows_core::Interface for CoreWebView2ServerCertificateErrorDetectedEventArgs {
    type Vtable =
        <ICoreWebView2ServerCertificateErrorDetectedEventArgs as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID =
        <ICoreWebView2ServerCertificateErrorDetectedEventArgs as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl core::ops::Deref for CoreWebView2ServerCertificateErrorDetectedEventArgs {
    type Target = ICoreWebView2ServerCertificateErrorDetectedEventArgs;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
impl windows_core::RuntimeName for CoreWebView2ServerCertificateErrorDetectedEventArgs {
    const NAME: &'static str =
        "Microsoft.Web.WebView2.Core.CoreWebView2ServerCertificateErrorDetectedEventArgs";
}
unsafe impl Send for CoreWebView2ServerCertificateErrorDetectedEventArgs {}
unsafe impl Sync for CoreWebView2ServerCertificateErrorDetectedEventArgs {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CoreWebView2Settings(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    CoreWebView2Settings,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl windows_core::RuntimeType for CoreWebView2Settings {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, ICoreWebView2Settings>();
}
unsafe impl windows_core::Interface for CoreWebView2Settings {
    type Vtable = <ICoreWebView2Settings as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <ICoreWebView2Settings as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl core::ops::Deref for CoreWebView2Settings {
    type Target = ICoreWebView2Settings;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
impl windows_core::RuntimeName for CoreWebView2Settings {
    const NAME: &'static str = "Microsoft.Web.WebView2.Core.CoreWebView2Settings";
}
unsafe impl Send for CoreWebView2Settings {}
unsafe impl Sync for CoreWebView2Settings {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CoreWebView2SharedBuffer(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    CoreWebView2SharedBuffer,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl windows_core::RuntimeType for CoreWebView2SharedBuffer {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, ICoreWebView2SharedBuffer>();
}
unsafe impl windows_core::Interface for CoreWebView2SharedBuffer {
    type Vtable = <ICoreWebView2SharedBuffer as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <ICoreWebView2SharedBuffer as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl core::ops::Deref for CoreWebView2SharedBuffer {
    type Target = ICoreWebView2SharedBuffer;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
impl windows_core::RuntimeName for CoreWebView2SharedBuffer {
    const NAME: &'static str = "Microsoft.Web.WebView2.Core.CoreWebView2SharedBuffer";
}
unsafe impl Send for CoreWebView2SharedBuffer {}
unsafe impl Sync for CoreWebView2SharedBuffer {}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct CoreWebView2SharedBufferAccess(pub i32);
impl CoreWebView2SharedBufferAccess {
    pub const ReadOnly: Self = Self(0);
    pub const ReadWrite: Self = Self(1);
}
impl windows_core::imp::TypeKind for CoreWebView2SharedBufferAccess {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for CoreWebView2SharedBufferAccess {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.Web.WebView2.Core.CoreWebView2SharedBufferAccess;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.Web.WebView2.Core.CoreWebView2SharedBufferAccess",
    );
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CoreWebView2SourceChangedEventArgs(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    CoreWebView2SourceChangedEventArgs,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl windows_core::RuntimeType for CoreWebView2SourceChangedEventArgs {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, ICoreWebView2SourceChangedEventArgs>();
}
unsafe impl windows_core::Interface for CoreWebView2SourceChangedEventArgs {
    type Vtable = <ICoreWebView2SourceChangedEventArgs as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID =
        <ICoreWebView2SourceChangedEventArgs as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl core::ops::Deref for CoreWebView2SourceChangedEventArgs {
    type Target = ICoreWebView2SourceChangedEventArgs;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
impl windows_core::RuntimeName for CoreWebView2SourceChangedEventArgs {
    const NAME: &'static str = "Microsoft.Web.WebView2.Core.CoreWebView2SourceChangedEventArgs";
}
unsafe impl Send for CoreWebView2SourceChangedEventArgs {}
unsafe impl Sync for CoreWebView2SourceChangedEventArgs {}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct CoreWebView2WebErrorStatus(pub i32);
impl CoreWebView2WebErrorStatus {
    pub const Unknown: Self = Self(0);
    pub const CertificateCommonNameIsIncorrect: Self = Self(1);
    pub const CertificateExpired: Self = Self(2);
    pub const ClientCertificateContainsErrors: Self = Self(3);
    pub const CertificateRevoked: Self = Self(4);
    pub const CertificateIsInvalid: Self = Self(5);
    pub const ServerUnreachable: Self = Self(6);
    pub const Timeout: Self = Self(7);
    pub const ErrorHttpInvalidServerResponse: Self = Self(8);
    pub const ConnectionAborted: Self = Self(9);
    pub const ConnectionReset: Self = Self(10);
    pub const Disconnected: Self = Self(11);
    pub const CannotConnect: Self = Self(12);
    pub const HostNameNotResolved: Self = Self(13);
    pub const OperationCanceled: Self = Self(14);
    pub const RedirectFailed: Self = Self(15);
    pub const UnexpectedError: Self = Self(16);
    pub const ValidAuthenticationCredentialsRequired: Self = Self(17);
    pub const ValidProxyAuthenticationRequired: Self = Self(18);
}
impl windows_core::imp::TypeKind for CoreWebView2WebErrorStatus {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for CoreWebView2WebErrorStatus {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.Web.WebView2.Core.CoreWebView2WebErrorStatus;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.Web.WebView2.Core.CoreWebView2WebErrorStatus",
    );
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CoreWebView2WebMessageReceivedEventArgs(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    CoreWebView2WebMessageReceivedEventArgs,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl windows_core::RuntimeType for CoreWebView2WebMessageReceivedEventArgs {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::for_class::<
        Self,
        ICoreWebView2WebMessageReceivedEventArgs,
    >();
}
unsafe impl windows_core::Interface for CoreWebView2WebMessageReceivedEventArgs {
    type Vtable = <ICoreWebView2WebMessageReceivedEventArgs as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID =
        <ICoreWebView2WebMessageReceivedEventArgs as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl core::ops::Deref for CoreWebView2WebMessageReceivedEventArgs {
    type Target = ICoreWebView2WebMessageReceivedEventArgs;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
impl windows_core::RuntimeName for CoreWebView2WebMessageReceivedEventArgs {
    const NAME: &'static str =
        "Microsoft.Web.WebView2.Core.CoreWebView2WebMessageReceivedEventArgs";
}
unsafe impl Send for CoreWebView2WebMessageReceivedEventArgs {}
unsafe impl Sync for CoreWebView2WebMessageReceivedEventArgs {}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct CoreWebView2WebResourceContext(pub i32);
impl CoreWebView2WebResourceContext {
    pub const All: Self = Self(0);
    pub const Document: Self = Self(1);
    pub const Stylesheet: Self = Self(2);
    pub const Image: Self = Self(3);
    pub const Media: Self = Self(4);
    pub const Font: Self = Self(5);
    pub const Script: Self = Self(6);
    pub const XmlHttpRequest: Self = Self(7);
    pub const Fetch: Self = Self(8);
    pub const TextTrack: Self = Self(9);
    pub const EventSource: Self = Self(10);
    pub const Websocket: Self = Self(11);
    pub const Manifest: Self = Self(12);
    pub const SignedExchange: Self = Self(13);
    pub const Ping: Self = Self(14);
    pub const CspViolationReport: Self = Self(15);
    pub const Other: Self = Self(16);
}
impl windows_core::imp::TypeKind for CoreWebView2WebResourceContext {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for CoreWebView2WebResourceContext {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.Web.WebView2.Core.CoreWebView2WebResourceContext;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.Web.WebView2.Core.CoreWebView2WebResourceContext",
    );
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CoreWebView2WebResourceRequest(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    CoreWebView2WebResourceRequest,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl windows_core::RuntimeType for CoreWebView2WebResourceRequest {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, ICoreWebView2WebResourceRequest>();
}
unsafe impl windows_core::Interface for CoreWebView2WebResourceRequest {
    type Vtable = <ICoreWebView2WebResourceRequest as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID =
        <ICoreWebView2WebResourceRequest as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl core::ops::Deref for CoreWebView2WebResourceRequest {
    type Target = ICoreWebView2WebResourceRequest;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
impl windows_core::RuntimeName for CoreWebView2WebResourceRequest {
    const NAME: &'static str = "Microsoft.Web.WebView2.Core.CoreWebView2WebResourceRequest";
}
unsafe impl Send for CoreWebView2WebResourceRequest {}
unsafe impl Sync for CoreWebView2WebResourceRequest {}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct CoreWebView2WebResourceRequestSourceKinds(pub u32);
impl CoreWebView2WebResourceRequestSourceKinds {
    pub const None: Self = Self(0);
    pub const Document: Self = Self(1);
    pub const SharedWorker: Self = Self(2);
    pub const ServiceWorker: Self = Self(4);
    pub const All: Self = Self(4294967295);
}
impl windows_core::imp::TypeKind for CoreWebView2WebResourceRequestSourceKinds {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for CoreWebView2WebResourceRequestSourceKinds {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.Web.WebView2.Core.CoreWebView2WebResourceRequestSourceKinds;u4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.Web.WebView2.Core.CoreWebView2WebResourceRequestSourceKinds",
    );
}
impl CoreWebView2WebResourceRequestSourceKinds {
    pub const fn contains(&self, other: Self) -> bool {
        self.0 & other.0 == other.0
    }
}
impl core::ops::BitOr for CoreWebView2WebResourceRequestSourceKinds {
    type Output = Self;
    fn bitor(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }
}
impl core::ops::BitAnd for CoreWebView2WebResourceRequestSourceKinds {
    type Output = Self;
    fn bitand(self, other: Self) -> Self {
        Self(self.0 & other.0)
    }
}
impl core::ops::BitOrAssign for CoreWebView2WebResourceRequestSourceKinds {
    fn bitor_assign(&mut self, other: Self) {
        self.0.bitor_assign(other.0);
    }
}
impl core::ops::BitAndAssign for CoreWebView2WebResourceRequestSourceKinds {
    fn bitand_assign(&mut self, other: Self) {
        self.0.bitand_assign(other.0);
    }
}
impl core::ops::Not for CoreWebView2WebResourceRequestSourceKinds {
    type Output = Self;
    fn not(self) -> Self {
        Self(self.0.not())
    }
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CoreWebView2WebResourceRequestedEventArgs(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    CoreWebView2WebResourceRequestedEventArgs,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl windows_core::RuntimeType for CoreWebView2WebResourceRequestedEventArgs {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::for_class::<
        Self,
        ICoreWebView2WebResourceRequestedEventArgs,
    >();
}
unsafe impl windows_core::Interface for CoreWebView2WebResourceRequestedEventArgs {
    type Vtable = <ICoreWebView2WebResourceRequestedEventArgs as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID =
        <ICoreWebView2WebResourceRequestedEventArgs as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl core::ops::Deref for CoreWebView2WebResourceRequestedEventArgs {
    type Target = ICoreWebView2WebResourceRequestedEventArgs;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
impl windows_core::RuntimeName for CoreWebView2WebResourceRequestedEventArgs {
    const NAME: &'static str =
        "Microsoft.Web.WebView2.Core.CoreWebView2WebResourceRequestedEventArgs";
}
unsafe impl Send for CoreWebView2WebResourceRequestedEventArgs {}
unsafe impl Sync for CoreWebView2WebResourceRequestedEventArgs {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CoreWebView2WebResourceResponse(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    CoreWebView2WebResourceResponse,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl windows_core::RuntimeType for CoreWebView2WebResourceResponse {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, ICoreWebView2WebResourceResponse>();
}
unsafe impl windows_core::Interface for CoreWebView2WebResourceResponse {
    type Vtable = <ICoreWebView2WebResourceResponse as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID =
        <ICoreWebView2WebResourceResponse as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl core::ops::Deref for CoreWebView2WebResourceResponse {
    type Target = ICoreWebView2WebResourceResponse;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
impl windows_core::RuntimeName for CoreWebView2WebResourceResponse {
    const NAME: &'static str = "Microsoft.Web.WebView2.Core.CoreWebView2WebResourceResponse";
}
unsafe impl Send for CoreWebView2WebResourceResponse {}
unsafe impl Sync for CoreWebView2WebResourceResponse {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CoreWebView2WebResourceResponseReceivedEventArgs(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    CoreWebView2WebResourceResponseReceivedEventArgs,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl windows_core::RuntimeType for CoreWebView2WebResourceResponseReceivedEventArgs {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::for_class::<
        Self,
        ICoreWebView2WebResourceResponseReceivedEventArgs,
    >();
}
unsafe impl windows_core::Interface for CoreWebView2WebResourceResponseReceivedEventArgs {
    type Vtable =
        <ICoreWebView2WebResourceResponseReceivedEventArgs as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID =
        <ICoreWebView2WebResourceResponseReceivedEventArgs as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl core::ops::Deref for CoreWebView2WebResourceResponseReceivedEventArgs {
    type Target = ICoreWebView2WebResourceResponseReceivedEventArgs;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
impl windows_core::RuntimeName for CoreWebView2WebResourceResponseReceivedEventArgs {
    const NAME: &'static str =
        "Microsoft.Web.WebView2.Core.CoreWebView2WebResourceResponseReceivedEventArgs";
}
unsafe impl Send for CoreWebView2WebResourceResponseReceivedEventArgs {}
unsafe impl Sync for CoreWebView2WebResourceResponseReceivedEventArgs {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CoreWindow(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    CoreWindow,
    windows_core::IUnknown,
    windows_core::IInspectable,
    ICoreWindow
);
windows_core::imp::required_hierarchy!(CoreWindow, ICorePointerRedirector);
impl CoreWindow {
    pub(crate) fn GetForCurrentThread() -> windows_core::Result<Self> {
        Self::ICoreWindowStatic(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).GetForCurrentThread)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        })
    }
    fn ICoreWindowStatic<R, F: FnOnce(&ICoreWindowStatic) -> windows_core::Result<R>>(
        callback: F,
    ) -> windows_core::Result<R> {
        static SHARED: windows_core::imp::FactoryCache<CoreWindow, ICoreWindowStatic> =
            windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
}
impl windows_core::RuntimeType for CoreWindow {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, ICoreWindow>();
}
unsafe impl windows_core::Interface for CoreWindow {
    type Vtable = <ICoreWindow as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <ICoreWindow as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl core::ops::Deref for CoreWindow {
    type Target = ICoreWindow;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
impl windows_core::RuntimeName for CoreWindow {
    const NAME: &'static str = "Windows.UI.Core.CoreWindow";
}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct CoreWindowActivationMode(pub i32);
impl CoreWindowActivationMode {
    pub const None: Self = Self(0);
    pub const Deactivated: Self = Self(1);
    pub const ActivatedNotForeground: Self = Self(2);
    pub const ActivatedInForeground: Self = Self(3);
}
impl windows_core::imp::TypeKind for CoreWindowActivationMode {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for CoreWindowActivationMode {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Windows.UI.Core.CoreWindowActivationMode;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::from_slice(b"Windows.UI.Core.CoreWindowActivationMode");
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CoreWindowEventArgs(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    CoreWindowEventArgs,
    windows_core::IUnknown,
    windows_core::IInspectable,
    ICoreWindowEventArgs
);
impl windows_core::RuntimeType for CoreWindowEventArgs {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, ICoreWindowEventArgs>();
}
unsafe impl windows_core::Interface for CoreWindowEventArgs {
    type Vtable = <ICoreWindowEventArgs as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <ICoreWindowEventArgs as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl core::ops::Deref for CoreWindowEventArgs {
    type Target = ICoreWindowEventArgs;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
impl windows_core::RuntimeName for CoreWindowEventArgs {
    const NAME: &'static str = "Windows.UI.Core.CoreWindowEventArgs";
}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct CoreWindowFlowDirection(pub i32);
impl CoreWindowFlowDirection {
    pub const LeftToRight: Self = Self(0);
    pub const RightToLeft: Self = Self(1);
}
impl windows_core::imp::TypeKind for CoreWindowFlowDirection {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for CoreWindowFlowDirection {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Windows.UI.Core.CoreWindowFlowDirection;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::from_slice(b"Windows.UI.Core.CoreWindowFlowDirection");
}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct CreationCollisionOption(pub i32);
impl CreationCollisionOption {
    pub const GenerateUniqueName: Self = Self(0);
    pub const ReplaceExisting: Self = Self(1);
    pub const FailIfExists: Self = Self(2);
    pub const OpenIfExists: Self = Self(3);
}
impl windows_core::imp::TypeKind for CreationCollisionOption {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for CreationCollisionOption {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Windows.Storage.CreationCollisionOption;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::from_slice(b"Windows.Storage.CreationCollisionOption");
}
windows_core::imp::define_interface!(
    DispatchedHandler,
    DispatchedHandler_Vtbl,
    0xd1f276c4_98d8_4636_bf49_eb79507548e9
);
impl windows_core::RuntimeType for DispatchedHandler {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_interface::<Self>();
}
impl DispatchedHandler {
    pub(crate) fn new<F: Fn() + Send + Sync + 'static>(invoke: F) -> Self {
        let com = windows_core::imp::DelegateBox::<Self, F>::new(
            &DispatchedHandlerBox::<F>::VTABLE,
            invoke,
        );
        unsafe { core::mem::transmute(windows_core::imp::box_new(com)) }
    }
}
#[repr(C)]
pub struct DispatchedHandler_Vtbl {
    base__: windows_core::IUnknown_Vtbl,
    Invoke: unsafe extern "system" fn(this: *mut core::ffi::c_void) -> windows_core::HRESULT,
}
struct DispatchedHandlerBox<F: Fn() + Send + Sync + 'static>(
    core::marker::PhantomData<(fn() -> F,)>,
);
impl<F: Fn() + Send + Sync + 'static> DispatchedHandlerBox<F> {
    const VTABLE: DispatchedHandler_Vtbl = DispatchedHandler_Vtbl {
        base__: windows_core::IUnknown_Vtbl {
            QueryInterface: windows_core::imp::DelegateBox::<DispatchedHandler, F>::QueryInterface,
            AddRef: windows_core::imp::DelegateBox::<DispatchedHandler, F>::AddRef,
            Release: windows_core::imp::DelegateBox::<DispatchedHandler, F>::Release,
        },
        Invoke: Self::Invoke,
    };
    unsafe extern "system" fn Invoke(this: *mut core::ffi::c_void) -> windows_core::HRESULT {
        unsafe {
            let this = &*(this as *mut *mut core::ffi::c_void
                as *mut windows_core::imp::DelegateBox<DispatchedHandler, F>);
            (this.invoke)();
            windows_core::HRESULT(0)
        }
    }
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DispatcherQueue(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    DispatcherQueue,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl windows_core::RuntimeType for DispatcherQueue {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IDispatcherQueue>();
}
unsafe impl windows_core::Interface for DispatcherQueue {
    type Vtable = <IDispatcherQueue as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IDispatcherQueue as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl core::ops::Deref for DispatcherQueue {
    type Target = IDispatcherQueue;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
impl windows_core::RuntimeName for DispatcherQueue {
    const NAME: &'static str = "Windows.System.DispatcherQueue";
}
unsafe impl Send for DispatcherQueue {}
unsafe impl Sync for DispatcherQueue {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DisplayRegion(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    DisplayRegion,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl windows_core::RuntimeType for DisplayRegion {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IDisplayRegion>();
}
unsafe impl windows_core::Interface for DisplayRegion {
    type Vtable = <IDisplayRegion as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IDisplayRegion as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl core::ops::Deref for DisplayRegion {
    type Target = IDisplayRegion;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
impl windows_core::RuntimeName for DisplayRegion {
    const NAME: &'static str = "Windows.UI.WindowManagement.DisplayRegion";
}
unsafe impl Send for DisplayRegion {}
unsafe impl Sync for DisplayRegion {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct EnteredBackgroundEventArgs(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    EnteredBackgroundEventArgs,
    windows_core::IUnknown,
    windows_core::IInspectable,
    IEnteredBackgroundEventArgs
);
impl windows_core::RuntimeType for EnteredBackgroundEventArgs {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IEnteredBackgroundEventArgs>();
}
unsafe impl windows_core::Interface for EnteredBackgroundEventArgs {
    type Vtable = <IEnteredBackgroundEventArgs as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IEnteredBackgroundEventArgs as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl core::ops::Deref for EnteredBackgroundEventArgs {
    type Target = IEnteredBackgroundEventArgs;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
impl windows_core::RuntimeName for EnteredBackgroundEventArgs {
    const NAME: &'static str = "Windows.ApplicationModel.EnteredBackgroundEventArgs";
}
unsafe impl Send for EnteredBackgroundEventArgs {}
unsafe impl Sync for EnteredBackgroundEventArgs {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct EventHandler<T>(windows_core::IUnknown, core::marker::PhantomData<T>)
where
    T: windows_core::RuntimeType + 'static;
unsafe impl<T: windows_core::RuntimeType + 'static> windows_core::Interface for EventHandler<T> {
    type Vtable = EventHandler_Vtbl<T>;
    const IID: windows_core::GUID =
        windows_core::GUID::from_signature(<Self as windows_core::RuntimeType>::SIGNATURE);
}
impl<T: windows_core::RuntimeType + 'static> windows_core::RuntimeType for EventHandler<T> {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::new()
        .push_slice(b"pinterface({9de1c535-6ae1-11e0-84e1-18a905bcc53f}")
        .push_slice(b";")
        .push_other(T::SIGNATURE)
        .push_slice(b")");
}
impl<T: windows_core::RuntimeType + 'static> EventHandler<T> {
    pub(crate) fn new<
        F: Fn(windows_core::Ref<windows_core::IInspectable>, windows_core::Ref<T>)
            + Send
            + Sync
            + 'static,
    >(
        invoke: F,
    ) -> Self {
        let com = windows_core::imp::DelegateBox::<Self, F>::new(
            &EventHandlerBox::<T, F>::VTABLE,
            invoke,
        );
        unsafe { core::mem::transmute(windows_core::imp::box_new(com)) }
    }
}
#[repr(C)]
pub struct EventHandler_Vtbl<T>
where
    T: windows_core::RuntimeType + 'static,
{
    base__: windows_core::IUnknown_Vtbl,
    Invoke: unsafe extern "system" fn(
        this: *mut core::ffi::c_void,
        sender: *mut core::ffi::c_void,
        args: windows_core::imp::AbiType<T>,
    ) -> windows_core::HRESULT,
    T: core::marker::PhantomData<T>,
}
struct EventHandlerBox<
    T,
    F: Fn(windows_core::Ref<windows_core::IInspectable>, windows_core::Ref<T>) + Send + Sync + 'static,
>(core::marker::PhantomData<(T, fn() -> F)>)
where
    T: windows_core::RuntimeType + 'static;
impl<
    T: windows_core::RuntimeType + 'static,
    F: Fn(windows_core::Ref<windows_core::IInspectable>, windows_core::Ref<T>) + Send + Sync + 'static,
> EventHandlerBox<T, F>
{
    const VTABLE: EventHandler_Vtbl<T> = EventHandler_Vtbl::<T> {
        base__: windows_core::IUnknown_Vtbl {
            QueryInterface: windows_core::imp::DelegateBox::<EventHandler<T>, F>::QueryInterface,
            AddRef: windows_core::imp::DelegateBox::<EventHandler<T>, F>::AddRef,
            Release: windows_core::imp::DelegateBox::<EventHandler<T>, F>::Release,
        },
        Invoke: Self::Invoke,
        T: core::marker::PhantomData::<T>,
    };
    unsafe extern "system" fn Invoke(
        this: *mut core::ffi::c_void,
        sender: *mut core::ffi::c_void,
        args: windows_core::imp::AbiType<T>,
    ) -> windows_core::HRESULT {
        unsafe {
            let this = &*(this as *mut *mut core::ffi::c_void
                as *mut windows_core::imp::DelegateBox<EventHandler<T>, F>);
            (this.invoke)(
                core::mem::transmute_copy(&sender),
                core::mem::transmute_copy(&args),
            );
            windows_core::HRESULT(0)
        }
    }
}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct FileAttributes(pub u32);
impl FileAttributes {
    pub const Normal: Self = Self(0);
    pub const ReadOnly: Self = Self(1);
    pub const Directory: Self = Self(16);
    pub const Archive: Self = Self(32);
    pub const Temporary: Self = Self(256);
    pub const LocallyIncomplete: Self = Self(512);
}
impl windows_core::imp::TypeKind for FileAttributes {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for FileAttributes {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::from_slice(b"enum(Windows.Storage.FileAttributes;u4)");
    const NAME: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::from_slice(b"Windows.Storage.FileAttributes");
}
impl FileAttributes {
    pub const fn contains(&self, other: Self) -> bool {
        self.0 & other.0 == other.0
    }
}
impl core::ops::BitOr for FileAttributes {
    type Output = Self;
    fn bitor(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }
}
impl core::ops::BitAnd for FileAttributes {
    type Output = Self;
    fn bitand(self, other: Self) -> Self {
        Self(self.0 & other.0)
    }
}
impl core::ops::BitOrAssign for FileAttributes {
    fn bitor_assign(&mut self, other: Self) {
        self.0.bitor_assign(other.0);
    }
}
impl core::ops::BitAndAssign for FileAttributes {
    fn bitand_assign(&mut self, other: Self) {
        self.0.bitand_assign(other.0);
    }
}
impl core::ops::Not for FileAttributes {
    type Output = Self;
    fn not(self) -> Self {
        Self(self.0.not())
    }
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FindRelatedPackagesOptions(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    FindRelatedPackagesOptions,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl windows_core::RuntimeType for FindRelatedPackagesOptions {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IFindRelatedPackagesOptions>();
}
unsafe impl windows_core::Interface for FindRelatedPackagesOptions {
    type Vtable = <IFindRelatedPackagesOptions as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IFindRelatedPackagesOptions as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl core::ops::Deref for FindRelatedPackagesOptions {
    type Target = IFindRelatedPackagesOptions;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
impl windows_core::RuntimeName for FindRelatedPackagesOptions {
    const NAME: &'static str = "Windows.ApplicationModel.FindRelatedPackagesOptions";
}
unsafe impl Send for FindRelatedPackagesOptions {}
unsafe impl Sync for FindRelatedPackagesOptions {}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct FullScreenSystemOverlayMode(pub i32);
impl FullScreenSystemOverlayMode {
    pub const Standard: Self = Self(0);
    pub const Minimal: Self = Self(1);
}
impl windows_core::imp::TypeKind for FullScreenSystemOverlayMode {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for FullScreenSystemOverlayMode {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Windows.UI.ViewManagement.FullScreenSystemOverlayMode;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Windows.UI.ViewManagement.FullScreenSystemOverlayMode",
    );
}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct GameControllerButtonLabel(pub i32);
impl GameControllerButtonLabel {
    pub const None: Self = Self(0);
    pub const XboxBack: Self = Self(1);
    pub const XboxStart: Self = Self(2);
    pub const XboxMenu: Self = Self(3);
    pub const XboxView: Self = Self(4);
    pub const XboxUp: Self = Self(5);
    pub const XboxDown: Self = Self(6);
    pub const XboxLeft: Self = Self(7);
    pub const XboxRight: Self = Self(8);
    pub const XboxA: Self = Self(9);
    pub const XboxB: Self = Self(10);
    pub const XboxX: Self = Self(11);
    pub const XboxY: Self = Self(12);
    pub const XboxLeftBumper: Self = Self(13);
    pub const XboxLeftTrigger: Self = Self(14);
    pub const XboxLeftStickButton: Self = Self(15);
    pub const XboxRightBumper: Self = Self(16);
    pub const XboxRightTrigger: Self = Self(17);
    pub const XboxRightStickButton: Self = Self(18);
    pub const XboxPaddle1: Self = Self(19);
    pub const XboxPaddle2: Self = Self(20);
    pub const XboxPaddle3: Self = Self(21);
    pub const XboxPaddle4: Self = Self(22);
    pub const Mode: Self = Self(23);
    pub const Select: Self = Self(24);
    pub const Menu: Self = Self(25);
    pub const View: Self = Self(26);
    pub const Back: Self = Self(27);
    pub const Start: Self = Self(28);
    pub const Options: Self = Self(29);
    pub const Share: Self = Self(30);
    pub const Up: Self = Self(31);
    pub const Down: Self = Self(32);
    pub const Left: Self = Self(33);
    pub const Right: Self = Self(34);
    pub const LetterA: Self = Self(35);
    pub const LetterB: Self = Self(36);
    pub const LetterC: Self = Self(37);
    pub const LetterL: Self = Self(38);
    pub const LetterR: Self = Self(39);
    pub const LetterX: Self = Self(40);
    pub const LetterY: Self = Self(41);
    pub const LetterZ: Self = Self(42);
    pub const Cross: Self = Self(43);
    pub const Circle: Self = Self(44);
    pub const Square: Self = Self(45);
    pub const Triangle: Self = Self(46);
    pub const LeftBumper: Self = Self(47);
    pub const LeftTrigger: Self = Self(48);
    pub const LeftStickButton: Self = Self(49);
    pub const Left1: Self = Self(50);
    pub const Left2: Self = Self(51);
    pub const Left3: Self = Self(52);
    pub const RightBumper: Self = Self(53);
    pub const RightTrigger: Self = Self(54);
    pub const RightStickButton: Self = Self(55);
    pub const Right1: Self = Self(56);
    pub const Right2: Self = Self(57);
    pub const Right3: Self = Self(58);
    pub const Paddle1: Self = Self(59);
    pub const Paddle2: Self = Self(60);
    pub const Paddle3: Self = Self(61);
    pub const Paddle4: Self = Self(62);
    pub const Plus: Self = Self(63);
    pub const Minus: Self = Self(64);
    pub const DownLeftArrow: Self = Self(65);
    pub const DialLeft: Self = Self(66);
    pub const DialRight: Self = Self(67);
    pub const Suspension: Self = Self(68);
}
impl windows_core::imp::TypeKind for GameControllerButtonLabel {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for GameControllerButtonLabel {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Windows.Gaming.Input.GameControllerButtonLabel;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Windows.Gaming.Input.GameControllerButtonLabel",
    );
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Gamepad(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    Gamepad,
    windows_core::IUnknown,
    windows_core::IInspectable
);
windows_core::imp::required_hierarchy!(Gamepad, IGameController, IGameControllerBatteryInfo);
impl Gamepad {
    pub(crate) fn GamepadAdded<F>(handler: F) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(windows_core::Ref<windows_core::IInspectable>, windows_core::Ref<Self>)
            + Send
            + Sync
            + 'static,
    {
        let handler: EventHandler<Self> = {
            let com = windows_core::imp::DelegateBox::<EventHandler<Self>, F>::new(
                &EventHandlerBox::<Self, F>::VTABLE,
                handler,
            );
            unsafe { core::mem::transmute(windows_core::imp::box_new(com)) }
        };
        Self::IGamepadStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(this).GamepadAdded)(
                windows_core::Interface::as_raw(this),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                this.clone(),
                token__,
                windows_core::Interface::vtable(this).RemoveGamepadAdded,
            ))
        })
    }
    pub(crate) fn GamepadRemoved<F>(handler: F) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(windows_core::Ref<windows_core::IInspectable>, windows_core::Ref<Self>)
            + Send
            + Sync
            + 'static,
    {
        let handler: EventHandler<Self> = {
            let com = windows_core::imp::DelegateBox::<EventHandler<Self>, F>::new(
                &EventHandlerBox::<Self, F>::VTABLE,
                handler,
            );
            unsafe { core::mem::transmute(windows_core::imp::box_new(com)) }
        };
        Self::IGamepadStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(this).GamepadRemoved)(
                windows_core::Interface::as_raw(this),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                this.clone(),
                token__,
                windows_core::Interface::vtable(this).RemoveGamepadRemoved,
            ))
        })
    }
    pub(crate) fn Gamepads() -> windows_core::Result<windows_collections::IVectorView<Self>> {
        Self::IGamepadStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Gamepads)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        })
    }
    pub(crate) fn FromGameController<P0>(gamecontroller: P0) -> windows_core::Result<Self>
    where
        P0: windows_core::Param<IGameController>,
    {
        Self::IGamepadStatics2(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).FromGameController)(
                windows_core::Interface::as_raw(this),
                gamecontroller.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        })
    }
    fn IGamepadStatics<R, F: FnOnce(&IGamepadStatics) -> windows_core::Result<R>>(
        callback: F,
    ) -> windows_core::Result<R> {
        static SHARED: windows_core::imp::FactoryCache<Gamepad, IGamepadStatics> =
            windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
    fn IGamepadStatics2<R, F: FnOnce(&IGamepadStatics2) -> windows_core::Result<R>>(
        callback: F,
    ) -> windows_core::Result<R> {
        static SHARED: windows_core::imp::FactoryCache<Gamepad, IGamepadStatics2> =
            windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
}
impl windows_core::RuntimeType for Gamepad {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IGamepad>();
}
unsafe impl windows_core::Interface for Gamepad {
    type Vtable = <IGamepad as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IGamepad as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl core::ops::Deref for Gamepad {
    type Target = IGamepad;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
impl windows_core::RuntimeName for Gamepad {
    const NAME: &'static str = "Windows.Gaming.Input.Gamepad";
}
unsafe impl Send for Gamepad {}
unsafe impl Sync for Gamepad {}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct GamepadButtons(pub u32);
impl GamepadButtons {
    pub const None: Self = Self(0);
    pub const Menu: Self = Self(1);
    pub const View: Self = Self(2);
    pub const A: Self = Self(4);
    pub const B: Self = Self(8);
    pub const X: Self = Self(16);
    pub const Y: Self = Self(32);
    pub const DPadUp: Self = Self(64);
    pub const DPadDown: Self = Self(128);
    pub const DPadLeft: Self = Self(256);
    pub const DPadRight: Self = Self(512);
    pub const LeftShoulder: Self = Self(1024);
    pub const RightShoulder: Self = Self(2048);
    pub const LeftThumbstick: Self = Self(4096);
    pub const RightThumbstick: Self = Self(8192);
    pub const Paddle1: Self = Self(16384);
    pub const Paddle2: Self = Self(32768);
    pub const Paddle3: Self = Self(65536);
    pub const Paddle4: Self = Self(131072);
}
impl windows_core::imp::TypeKind for GamepadButtons {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for GamepadButtons {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::from_slice(b"enum(Windows.Gaming.Input.GamepadButtons;u4)");
    const NAME: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::from_slice(b"Windows.Gaming.Input.GamepadButtons");
}
impl GamepadButtons {
    pub const fn contains(&self, other: Self) -> bool {
        self.0 & other.0 == other.0
    }
}
impl core::ops::BitOr for GamepadButtons {
    type Output = Self;
    fn bitor(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }
}
impl core::ops::BitAnd for GamepadButtons {
    type Output = Self;
    fn bitand(self, other: Self) -> Self {
        Self(self.0 & other.0)
    }
}
impl core::ops::BitOrAssign for GamepadButtons {
    fn bitor_assign(&mut self, other: Self) {
        self.0.bitor_assign(other.0);
    }
}
impl core::ops::BitAndAssign for GamepadButtons {
    fn bitand_assign(&mut self, other: Self) {
        self.0.bitand_assign(other.0);
    }
}
impl core::ops::Not for GamepadButtons {
    type Output = Self;
    fn not(self) -> Self {
        Self(self.0.not())
    }
}
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct GamepadReading {
    pub timestamp: u64,
    pub buttons: GamepadButtons,
    pub left_trigger: f64,
    pub right_trigger: f64,
    pub left_thumbstick_x: f64,
    pub left_thumbstick_y: f64,
    pub right_thumbstick_x: f64,
    pub right_thumbstick_y: f64,
}
impl windows_core::imp::TypeKind for GamepadReading {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for GamepadReading {
    const SIGNATURE : windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice (b"struct(Windows.Gaming.Input.GamepadReading;u8;enum(Windows.Gaming.Input.GamepadButtons;u4);f8;f8;f8;f8;f8;f8)") ;
    const NAME: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::from_slice(b"Windows.Gaming.Input.GamepadReading");
}
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct GamepadVibration {
    pub left_motor: f64,
    pub right_motor: f64,
    pub left_trigger: f64,
    pub right_trigger: f64,
}
impl windows_core::imp::TypeKind for GamepadVibration {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for GamepadVibration {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"struct(Windows.Gaming.Input.GamepadVibration;f8;f8;f8;f8)",
    );
    const NAME: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::from_slice(b"Windows.Gaming.Input.GamepadVibration");
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Headset(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    Headset,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl windows_core::RuntimeType for Headset {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IHeadset>();
}
unsafe impl windows_core::Interface for Headset {
    type Vtable = <IHeadset as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IHeadset as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl core::ops::Deref for Headset {
    type Target = IHeadset;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
impl windows_core::RuntimeName for Headset {
    const NAME: &'static str = "Windows.Gaming.Input.Headset";
}
unsafe impl Send for Headset {}
unsafe impl Sync for Headset {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct HostedViewClosingEventArgs(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    HostedViewClosingEventArgs,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl windows_core::RuntimeType for HostedViewClosingEventArgs {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IHostedViewClosingEventArgs>();
}
unsafe impl windows_core::Interface for HostedViewClosingEventArgs {
    type Vtable = <IHostedViewClosingEventArgs as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IHostedViewClosingEventArgs as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl core::ops::Deref for HostedViewClosingEventArgs {
    type Target = IHostedViewClosingEventArgs;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
impl windows_core::RuntimeName for HostedViewClosingEventArgs {
    const NAME: &'static str = "Windows.ApplicationModel.Core.HostedViewClosingEventArgs";
}
unsafe impl Send for HostedViewClosingEventArgs {}
unsafe impl Sync for HostedViewClosingEventArgs {}
windows_core::imp::define_winrt_interface!(
    IAcceleratorKeyEventArgs,
    IAcceleratorKeyEventArgs_Vtbl,
    0xff1c4c4a_9287_470b_836e_9086e3126ade
);
#[repr(C)]
pub struct IAcceleratorKeyEventArgs_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    IActivatedEventArgs,
    IActivatedEventArgs_Vtbl,
    0xcf651713_cd08_4fd8_b697_a281b6544e2e
);
windows_core::imp::interface_hierarchy!(
    IActivatedEventArgs,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl IActivatedEventArgs {
    pub(crate) fn Kind(&self) -> windows_core::Result<ActivationKind> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Kind)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub(crate) fn PreviousExecutionState(&self) -> windows_core::Result<ApplicationExecutionState> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).PreviousExecutionState)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub(crate) fn SplashScreen(&self) -> windows_core::Result<SplashScreen> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).SplashScreen)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
}
#[repr(C)]
pub struct IActivatedEventArgs_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Kind: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut ActivationKind,
    ) -> windows_core::HRESULT,
    pub PreviousExecutionState: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut ApplicationExecutionState,
    ) -> windows_core::HRESULT,
    pub SplashScreen: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IAppInstallerInfo,
    IAppInstallerInfo_Vtbl,
    0x29ab2ac0_d4f6_42a3_adcd_d6583c659508
);
#[repr(C)]
pub struct IAppInstallerInfo_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    IAppListEntry,
    IAppListEntry_Vtbl,
    0xef00f07f_2108_490a_877a_8a9f17c25fad
);
#[repr(C)]
pub struct IAppListEntry_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    IApplicationData,
    IApplicationData_Vtbl,
    0xc3da6fb7_b744_4b45_b0b8_223a0938d0dc
);
impl IApplicationData {
    pub(crate) fn Version(&self) -> windows_core::Result<u32> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Version)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub(crate) fn SetVersionAsync<P1>(
        &self,
        desiredversion: u32,
        handler: P1,
    ) -> windows_core::Result<windows_future::IAsyncAction>
    where
        P1: windows_core::Param<ApplicationDataSetVersionHandler>,
    {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).SetVersionAsync)(
                windows_core::Interface::as_raw(self),
                desiredversion,
                handler.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub(crate) fn ClearAllAsync(&self) -> windows_core::Result<windows_future::IAsyncAction> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ClearAllAsync)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub(crate) fn ClearAsync(
        &self,
        locality: ApplicationDataLocality,
    ) -> windows_core::Result<windows_future::IAsyncAction> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ClearAsync)(
                windows_core::Interface::as_raw(self),
                locality,
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub(crate) fn LocalSettings(&self) -> windows_core::Result<ApplicationDataContainer> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).LocalSettings)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub(crate) fn RoamingSettings(&self) -> windows_core::Result<ApplicationDataContainer> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).RoamingSettings)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub(crate) fn LocalFolder(&self) -> windows_core::Result<StorageFolder> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).LocalFolder)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub(crate) fn RoamingFolder(&self) -> windows_core::Result<StorageFolder> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).RoamingFolder)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub(crate) fn TemporaryFolder(&self) -> windows_core::Result<StorageFolder> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).TemporaryFolder)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub(crate) fn DataChanged<F>(
        &self,
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(windows_core::Ref<ApplicationData>, windows_core::Ref<windows_core::IInspectable>)
            + Send
            + Sync
            + 'static,
    {
        let handler: TypedEventHandler<ApplicationData, windows_core::IInspectable> = {
            let com = windows_core::imp::DelegateBox::<
                TypedEventHandler<ApplicationData, windows_core::IInspectable>,
                F,
            >::new(
                &TypedEventHandlerBox::<ApplicationData, windows_core::IInspectable, F>::VTABLE,
                handler,
            );
            unsafe { core::mem::transmute(windows_core::imp::box_new(com)) }
        };
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self).DataChanged)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemoveDataChanged,
            ))
        }
    }
    pub(crate) fn SignalDataChanged(&self) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SignalDataChanged)(
                windows_core::Interface::as_raw(self),
            )
            .ok()
        }
    }
    pub(crate) fn RoamingStorageQuota(&self) -> windows_core::Result<u64> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).RoamingStorageQuota)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
}
#[repr(C)]
pub struct IApplicationData_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Version:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut u32) -> windows_core::HRESULT,
    pub SetVersionAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        u32,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub ClearAllAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub ClearAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        ApplicationDataLocality,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub LocalSettings: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub RoamingSettings: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub LocalFolder: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub RoamingFolder: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub TemporaryFolder: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub DataChanged: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveDataChanged:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
    pub SignalDataChanged:
        unsafe extern "system" fn(*mut core::ffi::c_void) -> windows_core::HRESULT,
    pub RoamingStorageQuota:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut u64) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IApplicationData2,
    IApplicationData2_Vtbl,
    0x9e65cd69_0ba3_4e32_be29_b02de6607638
);
impl IApplicationData2 {
    pub(crate) fn LocalCacheFolder(&self) -> windows_core::Result<StorageFolder> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).LocalCacheFolder)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
}
#[repr(C)]
pub struct IApplicationData2_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub LocalCacheFolder: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IApplicationData3,
    IApplicationData3_Vtbl,
    0xdc222cf4_2772_4c1d_aa2c_c9f743ade8d1
);
impl IApplicationData3 {
    pub(crate) fn GetPublisherCacheFolder(
        &self,
        foldername: &str,
    ) -> windows_core::Result<StorageFolder> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).GetPublisherCacheFolder)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(&windows_core::HSTRING::from(foldername)),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub(crate) fn ClearPublisherCacheFolderAsync(
        &self,
        foldername: &str,
    ) -> windows_core::Result<windows_future::IAsyncAction> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ClearPublisherCacheFolderAsync)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(&windows_core::HSTRING::from(foldername)),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub(crate) fn SharedLocalFolder(&self) -> windows_core::Result<StorageFolder> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).SharedLocalFolder)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
}
#[repr(C)]
pub struct IApplicationData3_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub GetPublisherCacheFolder: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub ClearPublisherCacheFolderAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub SharedLocalFolder: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IApplicationDataContainer,
    IApplicationDataContainer_Vtbl,
    0xc5aefd1e_f467_40ba_8566_ab640a441e1d
);
#[repr(C)]
pub struct IApplicationDataContainer_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    IApplicationDataStatics,
    IApplicationDataStatics_Vtbl,
    0x5612147b_e843_45e3_94d8_06169e3c8e17
);
#[repr(C)]
pub struct IApplicationDataStatics_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Current: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IApplicationDataStatics2,
    IApplicationDataStatics2_Vtbl,
    0xcd606211_cf49_40a4_a47c_c7f0dbba8107
);
#[repr(C)]
pub struct IApplicationDataStatics2_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub GetForUserAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IApplicationView,
    IApplicationView_Vtbl,
    0xd222d519_4361_451e_96c4_60f4f9742db0
);
impl IApplicationView {
    pub(crate) fn Orientation(&self) -> windows_core::Result<ApplicationViewOrientation> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Orientation)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub(crate) fn AdjacentToLeftDisplayEdge(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).AdjacentToLeftDisplayEdge)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub(crate) fn AdjacentToRightDisplayEdge(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).AdjacentToRightDisplayEdge)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub(crate) fn IsFullScreen(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).IsFullScreen)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub(crate) fn IsOnLockScreen(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).IsOnLockScreen)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub(crate) fn IsScreenCaptureEnabled(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).IsScreenCaptureEnabled)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub(crate) fn SetIsScreenCaptureEnabled(&self, value: bool) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetIsScreenCaptureEnabled)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub(crate) fn SetTitle(&self, value: &str) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetTitle)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(&windows_core::HSTRING::from(value)),
            )
            .ok()
        }
    }
    pub(crate) fn Title(&self) -> windows_core::Result<String> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Title)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| {
                let hstring: windows_core::HSTRING = core::mem::transmute(result__);
                hstring.to_string_lossy()
            })
        }
    }
    pub(crate) fn Id(&self) -> windows_core::Result<i32> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Id)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub(crate) fn Consolidated<F>(
        &self,
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(
                windows_core::Ref<ApplicationView>,
                windows_core::Ref<ApplicationViewConsolidatedEventArgs>,
            ) + Send
            + Sync
            + 'static,
    {
        let handler: TypedEventHandler<ApplicationView, ApplicationViewConsolidatedEventArgs> = {
            let com = windows_core::imp::DelegateBox::< TypedEventHandler < ApplicationView , ApplicationViewConsolidatedEventArgs > , F >::new (& TypedEventHandlerBox::< ApplicationView , ApplicationViewConsolidatedEventArgs , F >::VTABLE , handler) ;
            unsafe { core::mem::transmute(windows_core::imp::box_new(com)) }
        };
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self).Consolidated)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemoveConsolidated,
            ))
        }
    }
}
#[repr(C)]
pub struct IApplicationView_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Orientation: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut ApplicationViewOrientation,
    ) -> windows_core::HRESULT,
    pub AdjacentToLeftDisplayEdge:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub AdjacentToRightDisplayEdge:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub IsFullScreen:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub IsOnLockScreen:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub IsScreenCaptureEnabled:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetIsScreenCaptureEnabled:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
    pub SetTitle: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Title: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Id: unsafe extern "system" fn(*mut core::ffi::c_void, *mut i32) -> windows_core::HRESULT,
    pub Consolidated: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveConsolidated:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IApplicationView2,
    IApplicationView2_Vtbl,
    0xe876b196_a545_40dc_b594_450cba68cc00
);
impl IApplicationView2 {
    pub(crate) fn SuppressSystemOverlays(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).SuppressSystemOverlays)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub(crate) fn SetSuppressSystemOverlays(&self, value: bool) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetSuppressSystemOverlays)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub(crate) fn VisibleBounds(&self) -> windows_core::Result<Rect> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).VisibleBounds)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub(crate) fn VisibleBoundsChanged<F>(
        &self,
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(windows_core::Ref<ApplicationView>, windows_core::Ref<windows_core::IInspectable>)
            + Send
            + Sync
            + 'static,
    {
        let handler: TypedEventHandler<ApplicationView, windows_core::IInspectable> = {
            let com = windows_core::imp::DelegateBox::<
                TypedEventHandler<ApplicationView, windows_core::IInspectable>,
                F,
            >::new(
                &TypedEventHandlerBox::<ApplicationView, windows_core::IInspectable, F>::VTABLE,
                handler,
            );
            unsafe { core::mem::transmute(windows_core::imp::box_new(com)) }
        };
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self).VisibleBoundsChanged)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemoveVisibleBoundsChanged,
            ))
        }
    }
    pub(crate) fn SetDesiredBoundsMode(
        &self,
        boundsmode: ApplicationViewBoundsMode,
    ) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).SetDesiredBoundsMode)(
                windows_core::Interface::as_raw(self),
                boundsmode,
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub(crate) fn DesiredBoundsMode(&self) -> windows_core::Result<ApplicationViewBoundsMode> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).DesiredBoundsMode)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
}
#[repr(C)]
pub struct IApplicationView2_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub SuppressSystemOverlays:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetSuppressSystemOverlays:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
    pub VisibleBounds:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut Rect) -> windows_core::HRESULT,
    pub VisibleBoundsChanged: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveVisibleBoundsChanged:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
    pub SetDesiredBoundsMode: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        ApplicationViewBoundsMode,
        *mut bool,
    ) -> windows_core::HRESULT,
    pub DesiredBoundsMode: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut ApplicationViewBoundsMode,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IApplicationView3,
    IApplicationView3_Vtbl,
    0x903c9ce5_793a_4fdf_a2b2_af1ac21e3108
);
impl IApplicationView3 {
    pub(crate) fn TitleBar(&self) -> windows_core::Result<ApplicationViewTitleBar> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).TitleBar)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub(crate) fn FullScreenSystemOverlayMode(
        &self,
    ) -> windows_core::Result<FullScreenSystemOverlayMode> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).FullScreenSystemOverlayMode)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub(crate) fn SetFullScreenSystemOverlayMode(
        &self,
        value: FullScreenSystemOverlayMode,
    ) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetFullScreenSystemOverlayMode)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub(crate) fn IsFullScreenMode(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).IsFullScreenMode)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub(crate) fn TryEnterFullScreenMode(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).TryEnterFullScreenMode)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub(crate) fn ExitFullScreenMode(&self) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).ExitFullScreenMode)(
                windows_core::Interface::as_raw(self),
            )
            .ok()
        }
    }
    pub(crate) fn ShowStandardSystemOverlays(&self) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).ShowStandardSystemOverlays)(
                windows_core::Interface::as_raw(self),
            )
            .ok()
        }
    }
    pub(crate) fn TryResizeView(&self, value: Size) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).TryResizeView)(
                windows_core::Interface::as_raw(self),
                value,
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub(crate) fn SetPreferredMinSize(&self, minsize: Size) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetPreferredMinSize)(
                windows_core::Interface::as_raw(self),
                minsize,
            )
            .ok()
        }
    }
}
#[repr(C)]
pub struct IApplicationView3_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub TitleBar: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub FullScreenSystemOverlayMode: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut FullScreenSystemOverlayMode,
    ) -> windows_core::HRESULT,
    pub SetFullScreenSystemOverlayMode: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        FullScreenSystemOverlayMode,
    ) -> windows_core::HRESULT,
    pub IsFullScreenMode:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub TryEnterFullScreenMode:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub ExitFullScreenMode:
        unsafe extern "system" fn(*mut core::ffi::c_void) -> windows_core::HRESULT,
    pub ShowStandardSystemOverlays:
        unsafe extern "system" fn(*mut core::ffi::c_void) -> windows_core::HRESULT,
    pub TryResizeView:
        unsafe extern "system" fn(*mut core::ffi::c_void, Size, *mut bool) -> windows_core::HRESULT,
    pub SetPreferredMinSize:
        unsafe extern "system" fn(*mut core::ffi::c_void, Size) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IApplicationView4,
    IApplicationView4_Vtbl,
    0x15e5cbec_9e0f_46b5_bc3f_9bf653e74b5e
);
impl IApplicationView4 {
    pub(crate) fn ViewMode(&self) -> windows_core::Result<ApplicationViewMode> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ViewMode)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub(crate) fn IsViewModeSupported(
        &self,
        viewmode: ApplicationViewMode,
    ) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).IsViewModeSupported)(
                windows_core::Interface::as_raw(self),
                viewmode,
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub(crate) fn TryEnterViewModeAsync(
        &self,
        viewmode: ApplicationViewMode,
    ) -> windows_core::Result<windows_future::IAsyncOperation<bool>> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).TryEnterViewModeAsync)(
                windows_core::Interface::as_raw(self),
                viewmode,
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub(crate) fn TryEnterViewModeWithPreferencesAsync<P1>(
        &self,
        viewmode: ApplicationViewMode,
        viewmodepreferences: P1,
    ) -> windows_core::Result<windows_future::IAsyncOperation<bool>>
    where
        P1: windows_core::Param<ViewModePreferences>,
    {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).TryEnterViewModeWithPreferencesAsync)(
                windows_core::Interface::as_raw(self),
                viewmode,
                viewmodepreferences.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub(crate) fn TryConsolidateAsync(
        &self,
    ) -> windows_core::Result<windows_future::IAsyncOperation<bool>> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).TryConsolidateAsync)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
}
#[repr(C)]
pub struct IApplicationView4_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub ViewMode: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut ApplicationViewMode,
    ) -> windows_core::HRESULT,
    pub IsViewModeSupported: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        ApplicationViewMode,
        *mut bool,
    ) -> windows_core::HRESULT,
    pub TryEnterViewModeAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        ApplicationViewMode,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub TryEnterViewModeWithPreferencesAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        ApplicationViewMode,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    )
        -> windows_core::HRESULT,
    pub TryConsolidateAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IApplicationView7,
    IApplicationView7_Vtbl,
    0xa0369647_5faf_5aa6_9c38_befbb12a071e
);
impl IApplicationView7 {
    pub(crate) fn PersistedStateId(&self) -> windows_core::Result<String> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).PersistedStateId)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| {
                let hstring: windows_core::HSTRING = core::mem::transmute(result__);
                hstring.to_string_lossy()
            })
        }
    }
    pub(crate) fn SetPersistedStateId(&self, value: &str) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetPersistedStateId)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(&windows_core::HSTRING::from(value)),
            )
            .ok()
        }
    }
}
#[repr(C)]
pub struct IApplicationView7_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub PersistedStateId: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub SetPersistedStateId: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IApplicationView9,
    IApplicationView9_Vtbl,
    0x9c6516f9_021a_5f01_93e5_9bdad2647574
);
impl IApplicationView9 {
    pub(crate) fn WindowingEnvironment(&self) -> windows_core::Result<WindowingEnvironment> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).WindowingEnvironment)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub(crate) fn GetDisplayRegions(
        &self,
    ) -> windows_core::Result<windows_collections::IVectorView<DisplayRegion>> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).GetDisplayRegions)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
}
#[repr(C)]
pub struct IApplicationView9_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub WindowingEnvironment: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub GetDisplayRegions: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IApplicationViewConsolidatedEventArgs,
    IApplicationViewConsolidatedEventArgs_Vtbl,
    0x514449ec_7ea2_4de7_a6a6_7dfbaaebb6fb
);
#[repr(C)]
pub struct IApplicationViewConsolidatedEventArgs_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    IApplicationViewFullscreenStatics,
    IApplicationViewFullscreenStatics_Vtbl,
    0xbc792ebd_64fe_4b65_a0c0_901ce2b68636
);
#[repr(C)]
pub struct IApplicationViewFullscreenStatics_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub TryUnsnapToFullscreen:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IApplicationViewInteropStatics,
    IApplicationViewInteropStatics_Vtbl,
    0xc446fb5d_4793_4896_a8e2_be57a8bb0f50
);
#[repr(C)]
pub struct IApplicationViewInteropStatics_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub GetApplicationViewIdForWindow: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i32,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IApplicationViewScaling,
    IApplicationViewScaling_Vtbl,
    0x1d0ddc23_23f3_4b2d_84fe_74bf37b48b66
);
#[repr(C)]
pub struct IApplicationViewScaling_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    IApplicationViewScalingStatics,
    IApplicationViewScalingStatics_Vtbl,
    0xb08fecf0_b946_45c8_a5e3_71f5aa78f861
);
#[repr(C)]
pub struct IApplicationViewScalingStatics_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub DisableLayoutScaling:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub TrySetDisableLayoutScaling:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool, *mut bool) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IApplicationViewStatics,
    IApplicationViewStatics_Vtbl,
    0x010a6306_c433_44e5_a9f2_bd84d4030a95
);
#[repr(C)]
pub struct IApplicationViewStatics_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Value: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut ApplicationViewState,
    ) -> windows_core::HRESULT,
    pub TryUnsnap:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IApplicationViewStatics2,
    IApplicationViewStatics2_Vtbl,
    0xaf338ae5_cf64_423c_85e5_f3e72448fb23
);
#[repr(C)]
pub struct IApplicationViewStatics2_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub GetForCurrentView: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub TerminateAppOnFinalViewClose:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetTerminateAppOnFinalViewClose:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IApplicationViewStatics3,
    IApplicationViewStatics3_Vtbl,
    0xa28d7594_8c41_4e13_9719_5164796fe4c7
);
#[repr(C)]
pub struct IApplicationViewStatics3_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub PreferredLaunchWindowingMode: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut ApplicationViewWindowingMode,
    ) -> windows_core::HRESULT,
    pub SetPreferredLaunchWindowingMode: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        ApplicationViewWindowingMode,
    ) -> windows_core::HRESULT,
    pub PreferredLaunchViewSize:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut Size) -> windows_core::HRESULT,
    pub SetPreferredLaunchViewSize:
        unsafe extern "system" fn(*mut core::ffi::c_void, Size) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IApplicationViewStatics4,
    IApplicationViewStatics4_Vtbl,
    0x08fd8d33_2611_5336_a315_d98e6366c9db
);
#[repr(C)]
pub struct IApplicationViewStatics4_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub ClearAllPersistedState:
        unsafe extern "system" fn(*mut core::ffi::c_void) -> windows_core::HRESULT,
    pub ClearPersistedState: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IApplicationViewTitleBar,
    IApplicationViewTitleBar_Vtbl,
    0x00924ac0_932b_4a6b_9c4b_dc38c82478ce
);
#[repr(C)]
pub struct IApplicationViewTitleBar_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    IApplicationViewWithContext,
    IApplicationViewWithContext_Vtbl,
    0xbd55d512_9dc1_44fc_8501_666625df60dc
);
impl IApplicationViewWithContext {
    pub(crate) fn UIContext(&self) -> windows_core::Result<UIContext> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).UIContext)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
}
#[repr(C)]
pub struct IApplicationViewWithContext_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub UIContext: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IAutomationProviderRequestedEventArgs,
    IAutomationProviderRequestedEventArgs_Vtbl,
    0x961ff258_21bf_4b42_a298_fa479d4c52e2
);
#[repr(C)]
pub struct IAutomationProviderRequestedEventArgs_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    IBackRequestedEventArgs,
    IBackRequestedEventArgs_Vtbl,
    0xd603d28a_e411_4a4e_ba41_6a327a8675bc
);
impl IBackRequestedEventArgs {
    pub(crate) fn Handled(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Handled)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub(crate) fn SetHandled(&self, value: bool) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetHandled)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
}
#[repr(C)]
pub struct IBackRequestedEventArgs_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Handled:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetHandled:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IBackgroundActivatedEventArgs,
    IBackgroundActivatedEventArgs_Vtbl,
    0xab14bee0_e760_440e_a91c_44796de3a92d
);
windows_core::imp::interface_hierarchy!(
    IBackgroundActivatedEventArgs,
    windows_core::IUnknown,
    windows_core::IInspectable
);
#[repr(C)]
pub struct IBackgroundActivatedEventArgs_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    IBasicProperties,
    IBasicProperties_Vtbl,
    0xd05d55db_785e_4a66_be02_9beec58aea81
);
#[repr(C)]
pub struct IBasicProperties_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    IBatteryReport,
    IBatteryReport_Vtbl,
    0xc9858c3a_4e13_420a_a8d0_24f18f395401
);
#[repr(C)]
pub struct IBatteryReport_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    ICharacterReceivedEventArgs,
    ICharacterReceivedEventArgs_Vtbl,
    0xc584659f_99b2_4bcc_bd33_04e63f42902e
);
#[repr(C)]
pub struct ICharacterReceivedEventArgs_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    IClosable,
    IClosable_Vtbl,
    0x30d5a829_7fa4_4026_83bb_d75bae4ea99e
);
windows_core::imp::interface_hierarchy!(
    IClosable,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl IClosable {
    pub(crate) fn Close(&self) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).Close)(windows_core::Interface::as_raw(self))
                .ok()
        }
    }
}
#[repr(C)]
pub struct IClosable_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Close: unsafe extern "system" fn(*mut core::ffi::c_void) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IClosestInteractiveBoundsRequestedEventArgs,
    IClosestInteractiveBoundsRequestedEventArgs_Vtbl,
    0x347c11d7_f6f8_40e3_b29f_ae50d3e86486
);
#[repr(C)]
pub struct IClosestInteractiveBoundsRequestedEventArgs_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    ICoreAcceleratorKeys,
    ICoreAcceleratorKeys_Vtbl,
    0x9ffdf7f5_b8c9_4ef0_b7d2_1de626561fc8
);
windows_core::imp::interface_hierarchy!(
    ICoreAcceleratorKeys,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl ICoreAcceleratorKeys {
    pub(crate) fn AcceleratorKeyActivated<F>(
        &self,
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(windows_core::Ref<CoreDispatcher>, windows_core::Ref<AcceleratorKeyEventArgs>)
            + Send
            + Sync
            + 'static,
    {
        let handler: TypedEventHandler<CoreDispatcher, AcceleratorKeyEventArgs> = {
            let com = windows_core::imp::DelegateBox::<
                TypedEventHandler<CoreDispatcher, AcceleratorKeyEventArgs>,
                F,
            >::new(
                &TypedEventHandlerBox::<CoreDispatcher, AcceleratorKeyEventArgs, F>::VTABLE,
                handler,
            );
            unsafe { core::mem::transmute(windows_core::imp::box_new(com)) }
        };
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self).AcceleratorKeyActivated)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemoveAcceleratorKeyActivated,
            ))
        }
    }
}
#[repr(C)]
pub struct ICoreAcceleratorKeys_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub AcceleratorKeyActivated: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveAcceleratorKeyActivated:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreApplication,
    ICoreApplication_Vtbl,
    0x0aacf7a4_5e1d_49df_8034_fb6a68bc5ed1
);
#[repr(C)]
pub struct ICoreApplication_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Id: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Suspending: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveSuspending:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
    pub Resuming: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveResuming:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
    pub Properties: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub GetCurrentView: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Run: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub RunWithActivationFactories: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreApplication2,
    ICoreApplication2_Vtbl,
    0x998681fb_1ab6_4b7f_be4a_9a0645224c04
);
#[repr(C)]
pub struct ICoreApplication2_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub BackgroundActivated: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveBackgroundActivated:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
    pub LeavingBackground: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveLeavingBackground:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
    pub EnteredBackground: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveEnteredBackground:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
    pub EnablePrelaunch:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreApplication3,
    ICoreApplication3_Vtbl,
    0xfeec0d39_598b_4507_8a67_772632580a57
);
#[repr(C)]
pub struct ICoreApplication3_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub RequestRestartAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub RequestRestartForUserAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreApplicationExit,
    ICoreApplicationExit_Vtbl,
    0xcf86461d_261e_4b72_9acd_44ed2ace6a29
);
#[repr(C)]
pub struct ICoreApplicationExit_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Exit: unsafe extern "system" fn(*mut core::ffi::c_void) -> windows_core::HRESULT,
    pub Exiting: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveExiting:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreApplicationUnhandledError,
    ICoreApplicationUnhandledError_Vtbl,
    0xf0e24ab0_dd09_42e1_b0bc_e0e131f78d7e
);
windows_core::imp::interface_hierarchy!(
    ICoreApplicationUnhandledError,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl ICoreApplicationUnhandledError {
    pub(crate) fn UnhandledErrorDetected<F>(
        &self,
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(
                windows_core::Ref<windows_core::IInspectable>,
                windows_core::Ref<UnhandledErrorDetectedEventArgs>,
            ) + Send
            + Sync
            + 'static,
    {
        let handler: EventHandler<UnhandledErrorDetectedEventArgs> = {
            let com = windows_core::imp::DelegateBox::<
                EventHandler<UnhandledErrorDetectedEventArgs>,
                F,
            >::new(
                &EventHandlerBox::<UnhandledErrorDetectedEventArgs, F>::VTABLE,
                handler,
            );
            unsafe { core::mem::transmute(windows_core::imp::box_new(com)) }
        };
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self).UnhandledErrorDetected)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemoveUnhandledErrorDetected,
            ))
        }
    }
}
#[repr(C)]
pub struct ICoreApplicationUnhandledError_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub UnhandledErrorDetected: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveUnhandledErrorDetected:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreApplicationUseCount,
    ICoreApplicationUseCount_Vtbl,
    0x518dc408_c077_475b_809e_0bc0c57e4b74
);
#[repr(C)]
pub struct ICoreApplicationUseCount_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub IncrementApplicationUseCount:
        unsafe extern "system" fn(*mut core::ffi::c_void) -> windows_core::HRESULT,
    pub DecrementApplicationUseCount:
        unsafe extern "system" fn(*mut core::ffi::c_void) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreApplicationView,
    ICoreApplicationView_Vtbl,
    0x638bb2db_451d_4661_b099_414f34ffb9f1
);
impl ICoreApplicationView {
    pub(crate) fn CoreWindow(&self) -> windows_core::Result<CoreWindow> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CoreWindow)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub(crate) fn Activated<F>(
        &self,
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(windows_core::Ref<CoreApplicationView>, windows_core::Ref<IActivatedEventArgs>)
            + Send
            + Sync
            + 'static,
    {
        let handler: TypedEventHandler<CoreApplicationView, IActivatedEventArgs> = {
            let com = windows_core::imp::DelegateBox::<
                TypedEventHandler<CoreApplicationView, IActivatedEventArgs>,
                F,
            >::new(
                &TypedEventHandlerBox::<CoreApplicationView, IActivatedEventArgs, F>::VTABLE,
                handler,
            );
            unsafe { core::mem::transmute(windows_core::imp::box_new(com)) }
        };
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self).Activated)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemoveActivated,
            ))
        }
    }
    pub(crate) fn IsMain(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).IsMain)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub(crate) fn IsHosted(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).IsHosted)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
}
#[repr(C)]
pub struct ICoreApplicationView_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub CoreWindow: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Activated: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveActivated:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
    pub IsMain:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub IsHosted:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreApplicationView2,
    ICoreApplicationView2_Vtbl,
    0x68eb7adf_917f_48eb_9aeb_7de53e086ab1
);
impl ICoreApplicationView2 {
    pub(crate) fn Dispatcher(&self) -> windows_core::Result<CoreDispatcher> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Dispatcher)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
}
#[repr(C)]
pub struct ICoreApplicationView2_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Dispatcher: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreApplicationView3,
    ICoreApplicationView3_Vtbl,
    0x07ebe1b3_a4cf_4550_ab70_b07e85330bc8
);
impl ICoreApplicationView3 {
    pub(crate) fn IsComponent(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).IsComponent)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub(crate) fn TitleBar(&self) -> windows_core::Result<CoreApplicationViewTitleBar> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).TitleBar)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub(crate) fn HostedViewClosing<F>(
        &self,
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(
                windows_core::Ref<CoreApplicationView>,
                windows_core::Ref<HostedViewClosingEventArgs>,
            ) + Send
            + Sync
            + 'static,
    {
        let handler: TypedEventHandler<CoreApplicationView, HostedViewClosingEventArgs> = {
            let com = windows_core::imp::DelegateBox::<
                TypedEventHandler<CoreApplicationView, HostedViewClosingEventArgs>,
                F,
            >::new(
                &TypedEventHandlerBox::<CoreApplicationView, HostedViewClosingEventArgs, F>::VTABLE,
                handler,
            );
            unsafe { core::mem::transmute(windows_core::imp::box_new(com)) }
        };
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self).HostedViewClosing)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemoveHostedViewClosing,
            ))
        }
    }
}
#[repr(C)]
pub struct ICoreApplicationView3_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub IsComponent:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub TitleBar: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub HostedViewClosing: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveHostedViewClosing:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreApplicationView5,
    ICoreApplicationView5_Vtbl,
    0x2bc095a8_8ef0_446d_9e60_3a3e0428c671
);
impl ICoreApplicationView5 {
    pub(crate) fn Properties(&self) -> windows_core::Result<IPropertySet> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Properties)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
}
#[repr(C)]
pub struct ICoreApplicationView5_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Properties: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreApplicationView6,
    ICoreApplicationView6_Vtbl,
    0xc119d49a_0679_49ba_803f_b79c5cf34cca
);
impl ICoreApplicationView6 {
    pub(crate) fn DispatcherQueue(&self) -> windows_core::Result<DispatcherQueue> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).DispatcherQueue)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
}
#[repr(C)]
pub struct ICoreApplicationView6_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub DispatcherQueue: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreApplicationViewTitleBar,
    ICoreApplicationViewTitleBar_Vtbl,
    0x006d35e3_e1f1_431b_9508_29b96926ac53
);
#[repr(C)]
pub struct ICoreApplicationViewTitleBar_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    ICoreCursor,
    ICoreCursor_Vtbl,
    0x96893acf_111d_442c_8a77_b87992f8e2d6
);
#[repr(C)]
pub struct ICoreCursor_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    ICoreDispatcher,
    ICoreDispatcher_Vtbl,
    0x60db2fa8_b705_4fde_a7d6_ebbb1891d39e
);
impl ICoreDispatcher {
    pub(crate) fn HasThreadAccess(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).HasThreadAccess)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub(crate) fn ProcessEvents(
        &self,
        options: CoreProcessEventsOption,
    ) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).ProcessEvents)(
                windows_core::Interface::as_raw(self),
                options,
            )
            .ok()
        }
    }
    pub(crate) fn RunAsync<P1>(
        &self,
        priority: CoreDispatcherPriority,
        agilecallback: P1,
    ) -> windows_core::Result<windows_future::IAsyncAction>
    where
        P1: windows_core::Param<DispatchedHandler>,
    {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).RunAsync)(
                windows_core::Interface::as_raw(self),
                priority,
                agilecallback.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub(crate) fn RunIdleAsync<P0>(
        &self,
        agilecallback: P0,
    ) -> windows_core::Result<windows_future::IAsyncAction>
    where
        P0: windows_core::Param<IdleDispatchedHandler>,
    {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).RunIdleAsync)(
                windows_core::Interface::as_raw(self),
                agilecallback.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
}
#[repr(C)]
pub struct ICoreDispatcher_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub HasThreadAccess:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub ProcessEvents: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        CoreProcessEventsOption,
    ) -> windows_core::HRESULT,
    pub RunAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        CoreDispatcherPriority,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub RunIdleAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreDispatcher2,
    ICoreDispatcher2_Vtbl,
    0x6f5e63c7_e3aa_4eae_b0e0_dcf321ca4b2f
);
impl ICoreDispatcher2 {
    pub(crate) fn TryRunAsync<P1>(
        &self,
        priority: CoreDispatcherPriority,
        agilecallback: P1,
    ) -> windows_core::Result<windows_future::IAsyncOperation<bool>>
    where
        P1: windows_core::Param<DispatchedHandler>,
    {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).TryRunAsync)(
                windows_core::Interface::as_raw(self),
                priority,
                agilecallback.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub(crate) fn TryRunIdleAsync<P0>(
        &self,
        agilecallback: P0,
    ) -> windows_core::Result<windows_future::IAsyncOperation<bool>>
    where
        P0: windows_core::Param<IdleDispatchedHandler>,
    {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).TryRunIdleAsync)(
                windows_core::Interface::as_raw(self),
                agilecallback.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
}
#[repr(C)]
pub struct ICoreDispatcher2_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub TryRunAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        CoreDispatcherPriority,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub TryRunIdleAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreDispatcherWithTaskPriority,
    ICoreDispatcherWithTaskPriority_Vtbl,
    0xbafaecad_484d_41be_ba80_1d58c65263ea
);
impl ICoreDispatcherWithTaskPriority {
    pub(crate) fn CurrentPriority(&self) -> windows_core::Result<CoreDispatcherPriority> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CurrentPriority)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub(crate) fn SetCurrentPriority(
        &self,
        value: CoreDispatcherPriority,
    ) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetCurrentPriority)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub(crate) fn ShouldYield(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ShouldYield)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub(crate) fn ShouldYieldToPriority(
        &self,
        priority: CoreDispatcherPriority,
    ) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ShouldYieldToPriority)(
                windows_core::Interface::as_raw(self),
                priority,
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub(crate) fn StopProcessEvents(&self) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).StopProcessEvents)(
                windows_core::Interface::as_raw(self),
            )
            .ok()
        }
    }
}
#[repr(C)]
pub struct ICoreDispatcherWithTaskPriority_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub CurrentPriority: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut CoreDispatcherPriority,
    ) -> windows_core::HRESULT,
    pub SetCurrentPriority: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        CoreDispatcherPriority,
    ) -> windows_core::HRESULT,
    pub ShouldYield:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub ShouldYieldToPriority: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        CoreDispatcherPriority,
        *mut bool,
    ) -> windows_core::HRESULT,
    pub StopProcessEvents:
        unsafe extern "system" fn(*mut core::ffi::c_void) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreImmersiveApplication,
    ICoreImmersiveApplication_Vtbl,
    0x1ada0e3e_e4a2_4123_b451_dc96bf800419
);
#[repr(C)]
pub struct ICoreImmersiveApplication_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Views: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub CreateNewView: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub MainView: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreImmersiveApplication2,
    ICoreImmersiveApplication2_Vtbl,
    0x828e1e36_e9e3_4cfc_9b66_48b78ea9bb2c
);
#[repr(C)]
pub struct ICoreImmersiveApplication2_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub CreateNewViewFromMainView: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreImmersiveApplication3,
    ICoreImmersiveApplication3_Vtbl,
    0x34a05b2f_ee0d_41e5_8314_cf10c91bf0af
);
#[repr(C)]
pub struct ICoreImmersiveApplication3_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub CreateNewViewWithViewSource: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICorePointerRedirector,
    ICorePointerRedirector_Vtbl,
    0x8f9d0c94_5688_4b0c_a9f1_f931f7fa3dc3
);
windows_core::imp::interface_hierarchy!(
    ICorePointerRedirector,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl ICorePointerRedirector {
    pub(crate) fn PointerRoutedAway<F>(
        &self,
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(windows_core::Ref<Self>, windows_core::Ref<PointerEventArgs>) + Send + Sync + 'static,
    {
        let handler: TypedEventHandler<Self, PointerEventArgs> = {
            let com =
                windows_core::imp::DelegateBox::<TypedEventHandler<Self, PointerEventArgs>, F>::new(
                    &TypedEventHandlerBox::<Self, PointerEventArgs, F>::VTABLE,
                    handler,
                );
            unsafe { core::mem::transmute(windows_core::imp::box_new(com)) }
        };
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self).PointerRoutedAway)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemovePointerRoutedAway,
            ))
        }
    }
    pub(crate) fn PointerRoutedTo<F>(
        &self,
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(windows_core::Ref<Self>, windows_core::Ref<PointerEventArgs>) + Send + Sync + 'static,
    {
        let handler: TypedEventHandler<Self, PointerEventArgs> = {
            let com =
                windows_core::imp::DelegateBox::<TypedEventHandler<Self, PointerEventArgs>, F>::new(
                    &TypedEventHandlerBox::<Self, PointerEventArgs, F>::VTABLE,
                    handler,
                );
            unsafe { core::mem::transmute(windows_core::imp::box_new(com)) }
        };
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self).PointerRoutedTo)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemovePointerRoutedTo,
            ))
        }
    }
    pub(crate) fn PointerRoutedReleased<F>(
        &self,
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(windows_core::Ref<Self>, windows_core::Ref<PointerEventArgs>) + Send + Sync + 'static,
    {
        let handler: TypedEventHandler<Self, PointerEventArgs> = {
            let com =
                windows_core::imp::DelegateBox::<TypedEventHandler<Self, PointerEventArgs>, F>::new(
                    &TypedEventHandlerBox::<Self, PointerEventArgs, F>::VTABLE,
                    handler,
                );
            unsafe { core::mem::transmute(windows_core::imp::box_new(com)) }
        };
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self).PointerRoutedReleased)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemovePointerRoutedReleased,
            ))
        }
    }
}
#[repr(C)]
pub struct ICorePointerRedirector_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub PointerRoutedAway: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemovePointerRoutedAway:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
    pub PointerRoutedTo: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemovePointerRoutedTo:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
    pub PointerRoutedReleased: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemovePointerRoutedReleased:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2,
    ICoreWebView2_Vtbl,
    0x3a3f559a_e5e9_5338_bb67_4eb0504a4f14
);
impl ICoreWebView2 {
    pub(crate) fn Settings(&self) -> windows_core::Result<CoreWebView2Settings> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Settings)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub(crate) fn Source(&self) -> windows_core::Result<String> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Source)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| {
                let hstring: windows_core::HSTRING = core::mem::transmute(result__);
                hstring.to_string_lossy()
            })
        }
    }
    pub(crate) fn BrowserProcessId(&self) -> windows_core::Result<u32> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).BrowserProcessId)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub(crate) fn CanGoBack(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CanGoBack)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub(crate) fn CanGoForward(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CanGoForward)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub(crate) fn DocumentTitle(&self) -> windows_core::Result<String> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).DocumentTitle)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| {
                let hstring: windows_core::HSTRING = core::mem::transmute(result__);
                hstring.to_string_lossy()
            })
        }
    }
    pub(crate) fn ContainsFullScreenElement(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ContainsFullScreenElement)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub(crate) fn NavigationStarting<F>(
        &self,
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(
                windows_core::Ref<CoreWebView2>,
                windows_core::Ref<CoreWebView2NavigationStartingEventArgs>,
            ) + Send
            + Sync
            + 'static,
    {
        let handler: TypedEventHandler<CoreWebView2, CoreWebView2NavigationStartingEventArgs> = {
            let com = windows_core::imp::DelegateBox::< TypedEventHandler < CoreWebView2 , CoreWebView2NavigationStartingEventArgs > , F >::new (& TypedEventHandlerBox::< CoreWebView2 , CoreWebView2NavigationStartingEventArgs , F >::VTABLE , handler) ;
            unsafe { core::mem::transmute(windows_core::imp::box_new(com)) }
        };
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self).NavigationStarting)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemoveNavigationStarting,
            ))
        }
    }
    pub(crate) fn ContentLoading<F>(
        &self,
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(
                windows_core::Ref<CoreWebView2>,
                windows_core::Ref<CoreWebView2ContentLoadingEventArgs>,
            ) + Send
            + Sync
            + 'static,
    {
        let handler: TypedEventHandler<CoreWebView2, CoreWebView2ContentLoadingEventArgs> = {
            let com = windows_core::imp::DelegateBox::< TypedEventHandler < CoreWebView2 , CoreWebView2ContentLoadingEventArgs > , F >::new (& TypedEventHandlerBox::< CoreWebView2 , CoreWebView2ContentLoadingEventArgs , F >::VTABLE , handler) ;
            unsafe { core::mem::transmute(windows_core::imp::box_new(com)) }
        };
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self).ContentLoading)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemoveContentLoading,
            ))
        }
    }
    pub(crate) fn SourceChanged<F>(
        &self,
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(
                windows_core::Ref<CoreWebView2>,
                windows_core::Ref<CoreWebView2SourceChangedEventArgs>,
            ) + Send
            + Sync
            + 'static,
    {
        let handler: TypedEventHandler<CoreWebView2, CoreWebView2SourceChangedEventArgs> = {
            let com = windows_core::imp::DelegateBox::< TypedEventHandler < CoreWebView2 , CoreWebView2SourceChangedEventArgs > , F >::new (& TypedEventHandlerBox::< CoreWebView2 , CoreWebView2SourceChangedEventArgs , F >::VTABLE , handler) ;
            unsafe { core::mem::transmute(windows_core::imp::box_new(com)) }
        };
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self).SourceChanged)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemoveSourceChanged,
            ))
        }
    }
    pub(crate) fn HistoryChanged<F>(
        &self,
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(windows_core::Ref<CoreWebView2>, windows_core::Ref<windows_core::IInspectable>)
            + Send
            + Sync
            + 'static,
    {
        let handler: TypedEventHandler<CoreWebView2, windows_core::IInspectable> = {
            let com = windows_core::imp::DelegateBox::<
                TypedEventHandler<CoreWebView2, windows_core::IInspectable>,
                F,
            >::new(
                &TypedEventHandlerBox::<CoreWebView2, windows_core::IInspectable, F>::VTABLE,
                handler,
            );
            unsafe { core::mem::transmute(windows_core::imp::box_new(com)) }
        };
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self).HistoryChanged)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemoveHistoryChanged,
            ))
        }
    }
    pub(crate) fn NavigationCompleted<F>(
        &self,
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(
                windows_core::Ref<CoreWebView2>,
                windows_core::Ref<CoreWebView2NavigationCompletedEventArgs>,
            ) + Send
            + Sync
            + 'static,
    {
        let handler: TypedEventHandler<CoreWebView2, CoreWebView2NavigationCompletedEventArgs> = {
            let com =
                windows_core::imp::DelegateBox::<
                    TypedEventHandler<CoreWebView2, CoreWebView2NavigationCompletedEventArgs>,
                    F,
                >::new(
                    &TypedEventHandlerBox::<
                        CoreWebView2,
                        CoreWebView2NavigationCompletedEventArgs,
                        F,
                    >::VTABLE,
                    handler,
                );
            unsafe { core::mem::transmute(windows_core::imp::box_new(com)) }
        };
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self).NavigationCompleted)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemoveNavigationCompleted,
            ))
        }
    }
    pub(crate) fn FrameNavigationStarting<F>(
        &self,
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(
                windows_core::Ref<CoreWebView2>,
                windows_core::Ref<CoreWebView2NavigationStartingEventArgs>,
            ) + Send
            + Sync
            + 'static,
    {
        let handler: TypedEventHandler<CoreWebView2, CoreWebView2NavigationStartingEventArgs> = {
            let com = windows_core::imp::DelegateBox::< TypedEventHandler < CoreWebView2 , CoreWebView2NavigationStartingEventArgs > , F >::new (& TypedEventHandlerBox::< CoreWebView2 , CoreWebView2NavigationStartingEventArgs , F >::VTABLE , handler) ;
            unsafe { core::mem::transmute(windows_core::imp::box_new(com)) }
        };
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self).FrameNavigationStarting)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemoveFrameNavigationStarting,
            ))
        }
    }
    pub(crate) fn FrameNavigationCompleted<F>(
        &self,
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(
                windows_core::Ref<CoreWebView2>,
                windows_core::Ref<CoreWebView2NavigationCompletedEventArgs>,
            ) + Send
            + Sync
            + 'static,
    {
        let handler: TypedEventHandler<CoreWebView2, CoreWebView2NavigationCompletedEventArgs> = {
            let com =
                windows_core::imp::DelegateBox::<
                    TypedEventHandler<CoreWebView2, CoreWebView2NavigationCompletedEventArgs>,
                    F,
                >::new(
                    &TypedEventHandlerBox::<
                        CoreWebView2,
                        CoreWebView2NavigationCompletedEventArgs,
                        F,
                    >::VTABLE,
                    handler,
                );
            unsafe { core::mem::transmute(windows_core::imp::box_new(com)) }
        };
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self).FrameNavigationCompleted)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemoveFrameNavigationCompleted,
            ))
        }
    }
    pub(crate) fn ScriptDialogOpening<F>(
        &self,
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(
                windows_core::Ref<CoreWebView2>,
                windows_core::Ref<CoreWebView2ScriptDialogOpeningEventArgs>,
            ) + Send
            + Sync
            + 'static,
    {
        let handler: TypedEventHandler<CoreWebView2, CoreWebView2ScriptDialogOpeningEventArgs> = {
            let com =
                windows_core::imp::DelegateBox::<
                    TypedEventHandler<CoreWebView2, CoreWebView2ScriptDialogOpeningEventArgs>,
                    F,
                >::new(
                    &TypedEventHandlerBox::<
                        CoreWebView2,
                        CoreWebView2ScriptDialogOpeningEventArgs,
                        F,
                    >::VTABLE,
                    handler,
                );
            unsafe { core::mem::transmute(windows_core::imp::box_new(com)) }
        };
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self).ScriptDialogOpening)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemoveScriptDialogOpening,
            ))
        }
    }
    pub(crate) fn PermissionRequested<F>(
        &self,
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(
                windows_core::Ref<CoreWebView2>,
                windows_core::Ref<CoreWebView2PermissionRequestedEventArgs>,
            ) + Send
            + Sync
            + 'static,
    {
        let handler: TypedEventHandler<CoreWebView2, CoreWebView2PermissionRequestedEventArgs> = {
            let com =
                windows_core::imp::DelegateBox::<
                    TypedEventHandler<CoreWebView2, CoreWebView2PermissionRequestedEventArgs>,
                    F,
                >::new(
                    &TypedEventHandlerBox::<
                        CoreWebView2,
                        CoreWebView2PermissionRequestedEventArgs,
                        F,
                    >::VTABLE,
                    handler,
                );
            unsafe { core::mem::transmute(windows_core::imp::box_new(com)) }
        };
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self).PermissionRequested)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemovePermissionRequested,
            ))
        }
    }
    pub(crate) fn ProcessFailed<F>(
        &self,
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(
                windows_core::Ref<CoreWebView2>,
                windows_core::Ref<CoreWebView2ProcessFailedEventArgs>,
            ) + Send
            + Sync
            + 'static,
    {
        let handler: TypedEventHandler<CoreWebView2, CoreWebView2ProcessFailedEventArgs> = {
            let com = windows_core::imp::DelegateBox::< TypedEventHandler < CoreWebView2 , CoreWebView2ProcessFailedEventArgs > , F >::new (& TypedEventHandlerBox::< CoreWebView2 , CoreWebView2ProcessFailedEventArgs , F >::VTABLE , handler) ;
            unsafe { core::mem::transmute(windows_core::imp::box_new(com)) }
        };
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self).ProcessFailed)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemoveProcessFailed,
            ))
        }
    }
    pub(crate) fn WebMessageReceived<F>(
        &self,
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(
                windows_core::Ref<CoreWebView2>,
                windows_core::Ref<CoreWebView2WebMessageReceivedEventArgs>,
            ) + Send
            + Sync
            + 'static,
    {
        let handler: TypedEventHandler<CoreWebView2, CoreWebView2WebMessageReceivedEventArgs> = {
            let com = windows_core::imp::DelegateBox::< TypedEventHandler < CoreWebView2 , CoreWebView2WebMessageReceivedEventArgs > , F >::new (& TypedEventHandlerBox::< CoreWebView2 , CoreWebView2WebMessageReceivedEventArgs , F >::VTABLE , handler) ;
            unsafe { core::mem::transmute(windows_core::imp::box_new(com)) }
        };
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self).WebMessageReceived)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemoveWebMessageReceived,
            ))
        }
    }
    pub(crate) fn NewWindowRequested<F>(
        &self,
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(
                windows_core::Ref<CoreWebView2>,
                windows_core::Ref<CoreWebView2NewWindowRequestedEventArgs>,
            ) + Send
            + Sync
            + 'static,
    {
        let handler: TypedEventHandler<CoreWebView2, CoreWebView2NewWindowRequestedEventArgs> = {
            let com = windows_core::imp::DelegateBox::< TypedEventHandler < CoreWebView2 , CoreWebView2NewWindowRequestedEventArgs > , F >::new (& TypedEventHandlerBox::< CoreWebView2 , CoreWebView2NewWindowRequestedEventArgs , F >::VTABLE , handler) ;
            unsafe { core::mem::transmute(windows_core::imp::box_new(com)) }
        };
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self).NewWindowRequested)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemoveNewWindowRequested,
            ))
        }
    }
    pub(crate) fn DocumentTitleChanged<F>(
        &self,
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(windows_core::Ref<CoreWebView2>, windows_core::Ref<windows_core::IInspectable>)
            + Send
            + Sync
            + 'static,
    {
        let handler: TypedEventHandler<CoreWebView2, windows_core::IInspectable> = {
            let com = windows_core::imp::DelegateBox::<
                TypedEventHandler<CoreWebView2, windows_core::IInspectable>,
                F,
            >::new(
                &TypedEventHandlerBox::<CoreWebView2, windows_core::IInspectable, F>::VTABLE,
                handler,
            );
            unsafe { core::mem::transmute(windows_core::imp::box_new(com)) }
        };
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self).DocumentTitleChanged)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemoveDocumentTitleChanged,
            ))
        }
    }
    pub(crate) fn ContainsFullScreenElementChanged<F>(
        &self,
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(windows_core::Ref<CoreWebView2>, windows_core::Ref<windows_core::IInspectable>)
            + Send
            + Sync
            + 'static,
    {
        let handler: TypedEventHandler<CoreWebView2, windows_core::IInspectable> = {
            let com = windows_core::imp::DelegateBox::<
                TypedEventHandler<CoreWebView2, windows_core::IInspectable>,
                F,
            >::new(
                &TypedEventHandlerBox::<CoreWebView2, windows_core::IInspectable, F>::VTABLE,
                handler,
            );
            unsafe { core::mem::transmute(windows_core::imp::box_new(com)) }
        };
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self).ContainsFullScreenElementChanged)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemoveContainsFullScreenElementChanged,
            ))
        }
    }
    pub(crate) fn WebResourceRequested<F>(
        &self,
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(
                windows_core::Ref<CoreWebView2>,
                windows_core::Ref<CoreWebView2WebResourceRequestedEventArgs>,
            ) + Send
            + Sync
            + 'static,
    {
        let handler: TypedEventHandler<CoreWebView2, CoreWebView2WebResourceRequestedEventArgs> = {
            let com =
                windows_core::imp::DelegateBox::<
                    TypedEventHandler<CoreWebView2, CoreWebView2WebResourceRequestedEventArgs>,
                    F,
                >::new(
                    &TypedEventHandlerBox::<
                        CoreWebView2,
                        CoreWebView2WebResourceRequestedEventArgs,
                        F,
                    >::VTABLE,
                    handler,
                );
            unsafe { core::mem::transmute(windows_core::imp::box_new(com)) }
        };
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self).WebResourceRequested)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemoveWebResourceRequested,
            ))
        }
    }
    pub(crate) fn WindowCloseRequested<F>(
        &self,
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(windows_core::Ref<CoreWebView2>, windows_core::Ref<windows_core::IInspectable>)
            + Send
            + Sync
            + 'static,
    {
        let handler: TypedEventHandler<CoreWebView2, windows_core::IInspectable> = {
            let com = windows_core::imp::DelegateBox::<
                TypedEventHandler<CoreWebView2, windows_core::IInspectable>,
                F,
            >::new(
                &TypedEventHandlerBox::<CoreWebView2, windows_core::IInspectable, F>::VTABLE,
                handler,
            );
            unsafe { core::mem::transmute(windows_core::imp::box_new(com)) }
        };
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self).WindowCloseRequested)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemoveWindowCloseRequested,
            ))
        }
    }
    pub(crate) fn Navigate(&self, uri: &str) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).Navigate)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(&windows_core::HSTRING::from(uri)),
            )
            .ok()
        }
    }
    pub(crate) fn NavigateToString(&self, htmlcontent: &str) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).NavigateToString)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(&windows_core::HSTRING::from(htmlcontent)),
            )
            .ok()
        }
    }
    pub(crate) fn AddScriptToExecuteOnDocumentCreatedAsync(
        &self,
        javascript: &str,
    ) -> windows_core::Result<windows_future::IAsyncOperation<windows_core::HSTRING>> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).AddScriptToExecuteOnDocumentCreatedAsync)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(&windows_core::HSTRING::from(javascript)),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub(crate) fn RemoveScriptToExecuteOnDocumentCreated(
        &self,
        id: &str,
    ) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).RemoveScriptToExecuteOnDocumentCreated)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(&windows_core::HSTRING::from(id)),
            )
            .ok()
        }
    }
    pub(crate) fn ExecuteScriptAsync(
        &self,
        javascript: &str,
    ) -> windows_core::Result<windows_future::IAsyncOperation<windows_core::HSTRING>> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ExecuteScriptAsync)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(&windows_core::HSTRING::from(javascript)),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub(crate) fn CapturePreviewAsync<P1>(
        &self,
        imageformat: CoreWebView2CapturePreviewImageFormat,
        imagestream: P1,
    ) -> windows_core::Result<windows_future::IAsyncAction>
    where
        P1: windows_core::Param<IRandomAccessStream>,
    {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CapturePreviewAsync)(
                windows_core::Interface::as_raw(self),
                imageformat,
                imagestream.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub(crate) fn Reload(&self) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).Reload)(windows_core::Interface::as_raw(self))
                .ok()
        }
    }
    pub(crate) fn PostWebMessageAsJson(&self, webmessageasjson: &str) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).PostWebMessageAsJson)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(&windows_core::HSTRING::from(webmessageasjson)),
            )
            .ok()
        }
    }
    pub(crate) fn PostWebMessageAsString(
        &self,
        webmessageasstring: &str,
    ) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).PostWebMessageAsString)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(&windows_core::HSTRING::from(webmessageasstring)),
            )
            .ok()
        }
    }
    pub(crate) fn CallDevToolsProtocolMethodAsync(
        &self,
        methodname: &str,
        parametersasjson: &str,
    ) -> windows_core::Result<windows_future::IAsyncOperation<windows_core::HSTRING>> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CallDevToolsProtocolMethodAsync)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(&windows_core::HSTRING::from(methodname)),
                core::mem::transmute_copy(&windows_core::HSTRING::from(parametersasjson)),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub(crate) fn GoBack(&self) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).GoBack)(windows_core::Interface::as_raw(self))
                .ok()
        }
    }
    pub(crate) fn GoForward(&self) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).GoForward)(windows_core::Interface::as_raw(self))
                .ok()
        }
    }
    pub(crate) fn GetDevToolsProtocolEventReceiver(
        &self,
        eventname: &str,
    ) -> windows_core::Result<CoreWebView2DevToolsProtocolEventReceiver> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).GetDevToolsProtocolEventReceiver)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(&windows_core::HSTRING::from(eventname)),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub(crate) fn Stop(&self) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).Stop)(windows_core::Interface::as_raw(self)).ok()
        }
    }
    pub(crate) fn AddHostObjectToScript<P1>(
        &self,
        name: &str,
        rawobject: P1,
    ) -> windows_core::Result<()>
    where
        P1: windows_core::Param<windows_core::IInspectable>,
    {
        unsafe {
            (windows_core::Interface::vtable(self).AddHostObjectToScript)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(&windows_core::HSTRING::from(name)),
                rawobject.param().abi(),
            )
            .ok()
        }
    }
    pub(crate) fn RemoveHostObjectFromScript(&self, name: &str) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).RemoveHostObjectFromScript)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(&windows_core::HSTRING::from(name)),
            )
            .ok()
        }
    }
    pub(crate) fn OpenDevToolsWindow(&self) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).OpenDevToolsWindow)(
                windows_core::Interface::as_raw(self),
            )
            .ok()
        }
    }
    pub(crate) fn AddWebResourceRequestedFilter(
        &self,
        uri: &str,
        resourcecontext: CoreWebView2WebResourceContext,
    ) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).AddWebResourceRequestedFilter)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(&windows_core::HSTRING::from(uri)),
                resourcecontext,
            )
            .ok()
        }
    }
    pub(crate) fn RemoveWebResourceRequestedFilter(
        &self,
        uri: &str,
        resourcecontext: CoreWebView2WebResourceContext,
    ) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).RemoveWebResourceRequestedFilter)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(&windows_core::HSTRING::from(uri)),
                resourcecontext,
            )
            .ok()
        }
    }
}
#[repr(C)]
pub struct ICoreWebView2_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Settings: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Source: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub BrowserProcessId:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut u32) -> windows_core::HRESULT,
    pub CanGoBack:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub CanGoForward:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub DocumentTitle: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub ContainsFullScreenElement:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub NavigationStarting: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveNavigationStarting:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
    pub ContentLoading: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveContentLoading:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
    pub SourceChanged: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveSourceChanged:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
    pub HistoryChanged: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveHistoryChanged:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
    pub NavigationCompleted: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveNavigationCompleted:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
    pub FrameNavigationStarting: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveFrameNavigationStarting:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
    pub FrameNavigationCompleted: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveFrameNavigationCompleted:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
    pub ScriptDialogOpening: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveScriptDialogOpening:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
    pub PermissionRequested: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemovePermissionRequested:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
    pub ProcessFailed: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveProcessFailed:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
    pub WebMessageReceived: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveWebMessageReceived:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
    pub NewWindowRequested: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveNewWindowRequested:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
    pub DocumentTitleChanged: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveDocumentTitleChanged:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
    pub ContainsFullScreenElementChanged: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveContainsFullScreenElementChanged:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
    pub WebResourceRequested: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveWebResourceRequested:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
    pub WindowCloseRequested: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveWindowCloseRequested:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
    pub Navigate: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub NavigateToString: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub AddScriptToExecuteOnDocumentCreatedAsync:
        unsafe extern "system" fn(
            *mut core::ffi::c_void,
            *mut core::ffi::c_void,
            *mut *mut core::ffi::c_void,
        ) -> windows_core::HRESULT,
    pub RemoveScriptToExecuteOnDocumentCreated: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    )
        -> windows_core::HRESULT,
    pub ExecuteScriptAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub CapturePreviewAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        CoreWebView2CapturePreviewImageFormat,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Reload: unsafe extern "system" fn(*mut core::ffi::c_void) -> windows_core::HRESULT,
    pub PostWebMessageAsJson: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub PostWebMessageAsString: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub CallDevToolsProtocolMethodAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub GoBack: unsafe extern "system" fn(*mut core::ffi::c_void) -> windows_core::HRESULT,
    pub GoForward: unsafe extern "system" fn(*mut core::ffi::c_void) -> windows_core::HRESULT,
    pub GetDevToolsProtocolEventReceiver: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Stop: unsafe extern "system" fn(*mut core::ffi::c_void) -> windows_core::HRESULT,
    pub AddHostObjectToScript: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub RemoveHostObjectFromScript: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub OpenDevToolsWindow:
        unsafe extern "system" fn(*mut core::ffi::c_void) -> windows_core::HRESULT,
    pub AddWebResourceRequestedFilter: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        CoreWebView2WebResourceContext,
    ) -> windows_core::HRESULT,
    pub RemoveWebResourceRequestedFilter: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        CoreWebView2WebResourceContext,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2AcceleratorKeyPressedEventArgs,
    ICoreWebView2AcceleratorKeyPressedEventArgs_Vtbl,
    0x41a56100_92a5_59d1_9e71_9222e33ae38b
);
#[repr(C)]
pub struct ICoreWebView2AcceleratorKeyPressedEventArgs_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2BasicAuthenticationRequestedEventArgs,
    ICoreWebView2BasicAuthenticationRequestedEventArgs_Vtbl,
    0x4b16330c_4ca5_555e_af21_164334405f63
);
#[repr(C)]
pub struct ICoreWebView2BasicAuthenticationRequestedEventArgs_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2BrowserProcessExitedEventArgs,
    ICoreWebView2BrowserProcessExitedEventArgs_Vtbl,
    0x79963f77_1484_5a46_b91f_dfc5c1a0ce14
);
#[repr(C)]
pub struct ICoreWebView2BrowserProcessExitedEventArgs_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2ClientCertificateRequestedEventArgs,
    ICoreWebView2ClientCertificateRequestedEventArgs_Vtbl,
    0x93287b55_31f9_55a0_b68b_d9841d7e1bf4
);
#[repr(C)]
pub struct ICoreWebView2ClientCertificateRequestedEventArgs_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2CompositionController,
    ICoreWebView2CompositionController_Vtbl,
    0x31bbb153_11b2_58e8_9beb_69f5c8e14420
);
#[repr(C)]
pub struct ICoreWebView2CompositionController_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2ContentLoadingEventArgs,
    ICoreWebView2ContentLoadingEventArgs_Vtbl,
    0x6cf95373_946c_5dae_9b3e_0fe23d5aa29f
);
#[repr(C)]
pub struct ICoreWebView2ContentLoadingEventArgs_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2ContextMenuItem,
    ICoreWebView2ContextMenuItem_Vtbl,
    0x2a65706f_941a_52cd_8651_a165586b0abf
);
#[repr(C)]
pub struct ICoreWebView2ContextMenuItem_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2ContextMenuRequestedEventArgs,
    ICoreWebView2ContextMenuRequestedEventArgs_Vtbl,
    0xd77bdd8c_9b3e_596e_ae80_320c0df4ecbc
);
#[repr(C)]
pub struct ICoreWebView2ContextMenuRequestedEventArgs_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2Controller,
    ICoreWebView2Controller_Vtbl,
    0xa588121c_53bf_590e_80e5_29d729cbd743
);
impl ICoreWebView2Controller {
    pub(crate) fn IsVisible(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).IsVisible)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub(crate) fn SetIsVisible(&self, value: bool) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetIsVisible)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub(crate) fn Bounds(&self) -> windows_core::Result<Rect> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Bounds)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub(crate) fn SetBounds(&self, value: Rect) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetBounds)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub(crate) fn ZoomFactor(&self) -> windows_core::Result<f64> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ZoomFactor)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub(crate) fn SetZoomFactor(&self, value: f64) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetZoomFactor)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub(crate) fn ParentWindow(
        &self,
    ) -> windows_core::Result<CoreWebView2ControllerWindowReference> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ParentWindow)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub(crate) fn SetParentWindow<P0>(&self, value: P0) -> windows_core::Result<()>
    where
        P0: windows_core::Param<CoreWebView2ControllerWindowReference>,
    {
        unsafe {
            (windows_core::Interface::vtable(self).SetParentWindow)(
                windows_core::Interface::as_raw(self),
                value.param().abi(),
            )
            .ok()
        }
    }
    pub(crate) fn CoreWebView2(&self) -> windows_core::Result<CoreWebView2> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CoreWebView2)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub(crate) fn ZoomFactorChanged<F>(
        &self,
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(
                windows_core::Ref<CoreWebView2Controller>,
                windows_core::Ref<windows_core::IInspectable>,
            ) + Send
            + Sync
            + 'static,
    {
        let handler: TypedEventHandler<CoreWebView2Controller, windows_core::IInspectable> = {
            let com = windows_core::imp::DelegateBox::< TypedEventHandler < CoreWebView2Controller , windows_core::IInspectable > , F >::new (& TypedEventHandlerBox::< CoreWebView2Controller , windows_core::IInspectable , F >::VTABLE , handler) ;
            unsafe { core::mem::transmute(windows_core::imp::box_new(com)) }
        };
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self).ZoomFactorChanged)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemoveZoomFactorChanged,
            ))
        }
    }
    pub(crate) fn MoveFocusRequested<F>(
        &self,
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(
                windows_core::Ref<CoreWebView2Controller>,
                windows_core::Ref<CoreWebView2MoveFocusRequestedEventArgs>,
            ) + Send
            + Sync
            + 'static,
    {
        let handler: TypedEventHandler<
            CoreWebView2Controller,
            CoreWebView2MoveFocusRequestedEventArgs,
        > = {
            let com = windows_core::imp::DelegateBox::<
                TypedEventHandler<CoreWebView2Controller, CoreWebView2MoveFocusRequestedEventArgs>,
                F,
            >::new(
                &TypedEventHandlerBox::<
                    CoreWebView2Controller,
                    CoreWebView2MoveFocusRequestedEventArgs,
                    F,
                >::VTABLE,
                handler,
            );
            unsafe { core::mem::transmute(windows_core::imp::box_new(com)) }
        };
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self).MoveFocusRequested)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemoveMoveFocusRequested,
            ))
        }
    }
    pub(crate) fn GotFocus<F>(&self, handler: F) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(
                windows_core::Ref<CoreWebView2Controller>,
                windows_core::Ref<windows_core::IInspectable>,
            ) + Send
            + Sync
            + 'static,
    {
        let handler: TypedEventHandler<CoreWebView2Controller, windows_core::IInspectable> = {
            let com = windows_core::imp::DelegateBox::< TypedEventHandler < CoreWebView2Controller , windows_core::IInspectable > , F >::new (& TypedEventHandlerBox::< CoreWebView2Controller , windows_core::IInspectable , F >::VTABLE , handler) ;
            unsafe { core::mem::transmute(windows_core::imp::box_new(com)) }
        };
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self).GotFocus)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemoveGotFocus,
            ))
        }
    }
    pub(crate) fn LostFocus<F>(
        &self,
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(
                windows_core::Ref<CoreWebView2Controller>,
                windows_core::Ref<windows_core::IInspectable>,
            ) + Send
            + Sync
            + 'static,
    {
        let handler: TypedEventHandler<CoreWebView2Controller, windows_core::IInspectable> = {
            let com = windows_core::imp::DelegateBox::< TypedEventHandler < CoreWebView2Controller , windows_core::IInspectable > , F >::new (& TypedEventHandlerBox::< CoreWebView2Controller , windows_core::IInspectable , F >::VTABLE , handler) ;
            unsafe { core::mem::transmute(windows_core::imp::box_new(com)) }
        };
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self).LostFocus)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemoveLostFocus,
            ))
        }
    }
    pub(crate) fn AcceleratorKeyPressed<F>(
        &self,
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(
                windows_core::Ref<CoreWebView2Controller>,
                windows_core::Ref<CoreWebView2AcceleratorKeyPressedEventArgs>,
            ) + Send
            + Sync
            + 'static,
    {
        let handler: TypedEventHandler<
            CoreWebView2Controller,
            CoreWebView2AcceleratorKeyPressedEventArgs,
        > = {
            let com = windows_core::imp::DelegateBox::<
                TypedEventHandler<
                    CoreWebView2Controller,
                    CoreWebView2AcceleratorKeyPressedEventArgs,
                >,
                F,
            >::new(
                &TypedEventHandlerBox::<
                    CoreWebView2Controller,
                    CoreWebView2AcceleratorKeyPressedEventArgs,
                    F,
                >::VTABLE,
                handler,
            );
            unsafe { core::mem::transmute(windows_core::imp::box_new(com)) }
        };
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self).AcceleratorKeyPressed)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemoveAcceleratorKeyPressed,
            ))
        }
    }
    pub(crate) fn SetBoundsAndZoomFactor(
        &self,
        bounds: Rect,
        zoomfactor: f64,
    ) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetBoundsAndZoomFactor)(
                windows_core::Interface::as_raw(self),
                bounds,
                zoomfactor,
            )
            .ok()
        }
    }
    pub(crate) fn MoveFocus(
        &self,
        reason: CoreWebView2MoveFocusReason,
    ) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).MoveFocus)(
                windows_core::Interface::as_raw(self),
                reason,
            )
            .ok()
        }
    }
    pub(crate) fn NotifyParentWindowPositionChanged(&self) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).NotifyParentWindowPositionChanged)(
                windows_core::Interface::as_raw(self),
            )
            .ok()
        }
    }
    pub(crate) fn Close(&self) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).Close)(windows_core::Interface::as_raw(self))
                .ok()
        }
    }
}
#[repr(C)]
pub struct ICoreWebView2Controller_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub IsVisible:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetIsVisible:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
    pub Bounds:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut Rect) -> windows_core::HRESULT,
    pub SetBounds: unsafe extern "system" fn(*mut core::ffi::c_void, Rect) -> windows_core::HRESULT,
    pub ZoomFactor:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut f64) -> windows_core::HRESULT,
    pub SetZoomFactor:
        unsafe extern "system" fn(*mut core::ffi::c_void, f64) -> windows_core::HRESULT,
    pub ParentWindow: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub SetParentWindow: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub CoreWebView2: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub ZoomFactorChanged: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveZoomFactorChanged:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
    pub MoveFocusRequested: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveMoveFocusRequested:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
    pub GotFocus: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveGotFocus:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
    pub LostFocus: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveLostFocus:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
    pub AcceleratorKeyPressed: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveAcceleratorKeyPressed:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
    pub SetBoundsAndZoomFactor:
        unsafe extern "system" fn(*mut core::ffi::c_void, Rect, f64) -> windows_core::HRESULT,
    pub MoveFocus: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        CoreWebView2MoveFocusReason,
    ) -> windows_core::HRESULT,
    pub NotifyParentWindowPositionChanged:
        unsafe extern "system" fn(*mut core::ffi::c_void) -> windows_core::HRESULT,
    pub Close: unsafe extern "system" fn(*mut core::ffi::c_void) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2Controller2,
    ICoreWebView2Controller2_Vtbl,
    0x0069c40b_2e8a_513f_9d9d_e0c2b64f7200
);
impl ICoreWebView2Controller2 {
    pub(crate) fn DefaultBackgroundColor(&self) -> windows_core::Result<Color> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).DefaultBackgroundColor)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub(crate) fn SetDefaultBackgroundColor(&self, value: Color) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetDefaultBackgroundColor)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
}
#[repr(C)]
pub struct ICoreWebView2Controller2_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub DefaultBackgroundColor:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut Color) -> windows_core::HRESULT,
    pub SetDefaultBackgroundColor:
        unsafe extern "system" fn(*mut core::ffi::c_void, Color) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2Controller3,
    ICoreWebView2Controller3_Vtbl,
    0xe5bae214_791a_5d13_9b76_a257d9fda2ac
);
impl ICoreWebView2Controller3 {
    pub(crate) fn RasterizationScale(&self) -> windows_core::Result<f64> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).RasterizationScale)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub(crate) fn SetRasterizationScale(&self, value: f64) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetRasterizationScale)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub(crate) fn ShouldDetectMonitorScaleChanges(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ShouldDetectMonitorScaleChanges)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub(crate) fn SetShouldDetectMonitorScaleChanges(
        &self,
        value: bool,
    ) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetShouldDetectMonitorScaleChanges)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub(crate) fn BoundsMode(&self) -> windows_core::Result<CoreWebView2BoundsMode> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).BoundsMode)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub(crate) fn SetBoundsMode(&self, value: CoreWebView2BoundsMode) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetBoundsMode)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub(crate) fn RasterizationScaleChanged<F>(
        &self,
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(
                windows_core::Ref<CoreWebView2Controller>,
                windows_core::Ref<windows_core::IInspectable>,
            ) + Send
            + Sync
            + 'static,
    {
        let handler: TypedEventHandler<CoreWebView2Controller, windows_core::IInspectable> = {
            let com = windows_core::imp::DelegateBox::< TypedEventHandler < CoreWebView2Controller , windows_core::IInspectable > , F >::new (& TypedEventHandlerBox::< CoreWebView2Controller , windows_core::IInspectable , F >::VTABLE , handler) ;
            unsafe { core::mem::transmute(windows_core::imp::box_new(com)) }
        };
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self).RasterizationScaleChanged)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemoveRasterizationScaleChanged,
            ))
        }
    }
}
#[repr(C)]
pub struct ICoreWebView2Controller3_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub RasterizationScale:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut f64) -> windows_core::HRESULT,
    pub SetRasterizationScale:
        unsafe extern "system" fn(*mut core::ffi::c_void, f64) -> windows_core::HRESULT,
    pub ShouldDetectMonitorScaleChanges:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetShouldDetectMonitorScaleChanges:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
    pub BoundsMode: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut CoreWebView2BoundsMode,
    ) -> windows_core::HRESULT,
    pub SetBoundsMode: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        CoreWebView2BoundsMode,
    ) -> windows_core::HRESULT,
    pub RasterizationScaleChanged: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveRasterizationScaleChanged:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2Controller4,
    ICoreWebView2Controller4_Vtbl,
    0x94e2862d_4638_54ba_92cf_e31a31499b78
);
impl ICoreWebView2Controller4 {
    pub(crate) fn AllowExternalDrop(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).AllowExternalDrop)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub(crate) fn SetAllowExternalDrop(&self, value: bool) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetAllowExternalDrop)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
}
#[repr(C)]
pub struct ICoreWebView2Controller4_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub AllowExternalDrop:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetAllowExternalDrop:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2ControllerOptions,
    ICoreWebView2ControllerOptions_Vtbl,
    0x3337e821_3606_5a0e_8e2f_0c1e57d743f7
);
#[repr(C)]
pub struct ICoreWebView2ControllerOptions_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2ControllerWindowReference,
    ICoreWebView2ControllerWindowReference_Vtbl,
    0x0feddad4_48a3_5cc4_9f61_e7adfd1e9c76
);
impl ICoreWebView2ControllerWindowReference {
    pub(crate) fn WindowHandle(&self) -> windows_core::Result<u64> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).WindowHandle)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub(crate) fn CoreWindow(&self) -> windows_core::Result<CoreWindow> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CoreWindow)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
}
#[repr(C)]
pub struct ICoreWebView2ControllerWindowReference_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub WindowHandle:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut u64) -> windows_core::HRESULT,
    pub CoreWindow: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2ControllerWindowReferenceStatics,
    ICoreWebView2ControllerWindowReferenceStatics_Vtbl,
    0xddf6ebf1_ebc6_5a34_9008_661c3a2eb767
);
#[repr(C)]
pub struct ICoreWebView2ControllerWindowReferenceStatics_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub CreateFromWindowHandle: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        u64,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub CreateFromCoreWindow: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2CookieManager,
    ICoreWebView2CookieManager_Vtbl,
    0x4098f516_adca_5563_aaa5_d7affd847aa3
);
#[repr(C)]
pub struct ICoreWebView2CookieManager_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2CrashReport,
    ICoreWebView2CrashReport_Vtbl,
    0xf64f1e46_c697_5e39_af5d_3f47dab454e8
);
#[repr(C)]
pub struct ICoreWebView2CrashReport_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2CustomSchemeRegistration,
    ICoreWebView2CustomSchemeRegistration_Vtbl,
    0x16dc60d9_ddec_5c3d_bc1f_4408d1875af1
);
#[repr(C)]
pub struct ICoreWebView2CustomSchemeRegistration_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2DOMContentLoadedEventArgs,
    ICoreWebView2DOMContentLoadedEventArgs_Vtbl,
    0xc474d0a3_24ac_59fc_b78b_da7562a6a052
);
#[repr(C)]
pub struct ICoreWebView2DOMContentLoadedEventArgs_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2DedicatedWorkerCreatedEventArgs,
    ICoreWebView2DedicatedWorkerCreatedEventArgs_Vtbl,
    0xe8e78c42_7605_58f8_9221_11b6bb9a42c2
);
#[repr(C)]
pub struct ICoreWebView2DedicatedWorkerCreatedEventArgs_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2DevToolsProtocolEventReceiver,
    ICoreWebView2DevToolsProtocolEventReceiver_Vtbl,
    0xb2a2be79_65fc_5537_8715_3d92bf31090b
);
#[repr(C)]
pub struct ICoreWebView2DevToolsProtocolEventReceiver_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2DiagnosticMonitor,
    ICoreWebView2DiagnosticMonitor_Vtbl,
    0x3b85b72b_086f_5aa9_a802_4d6eb5505fc2
);
#[repr(C)]
pub struct ICoreWebView2DiagnosticMonitor_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2DispatchAdapter,
    ICoreWebView2DispatchAdapter_Vtbl,
    0x7888a42d_18f3_5966_80cb_8cc25351bd0a
);
windows_core::imp::interface_hierarchy!(
    ICoreWebView2DispatchAdapter,
    windows_core::IUnknown,
    windows_core::IInspectable
);
#[repr(C)]
pub struct ICoreWebView2DispatchAdapter_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2DownloadStartingEventArgs,
    ICoreWebView2DownloadStartingEventArgs_Vtbl,
    0x45d982ba_9256_5b35_b023_26a438599110
);
#[repr(C)]
pub struct ICoreWebView2DownloadStartingEventArgs_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2Environment,
    ICoreWebView2Environment_Vtbl,
    0xd8cc7831_b783_556b_b9ce_899c1e95d585
);
impl ICoreWebView2Environment {
    pub(crate) fn BrowserVersionString(&self) -> windows_core::Result<String> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).BrowserVersionString)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| {
                let hstring: windows_core::HSTRING = core::mem::transmute(result__);
                hstring.to_string_lossy()
            })
        }
    }
    pub(crate) fn NewBrowserVersionAvailable<F>(
        &self,
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(
                windows_core::Ref<CoreWebView2Environment>,
                windows_core::Ref<windows_core::IInspectable>,
            ) + Send
            + Sync
            + 'static,
    {
        let handler: TypedEventHandler<CoreWebView2Environment, windows_core::IInspectable> = {
            let com = windows_core::imp::DelegateBox::< TypedEventHandler < CoreWebView2Environment , windows_core::IInspectable > , F >::new (& TypedEventHandlerBox::< CoreWebView2Environment , windows_core::IInspectable , F >::VTABLE , handler) ;
            unsafe { core::mem::transmute(windows_core::imp::box_new(com)) }
        };
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self).NewBrowserVersionAvailable)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemoveNewBrowserVersionAvailable,
            ))
        }
    }
    pub(crate) fn CreateCoreWebView2ControllerAsync<P0>(
        &self,
        parentwindow: P0,
    ) -> windows_core::Result<windows_future::IAsyncOperation<CoreWebView2Controller>>
    where
        P0: windows_core::Param<CoreWebView2ControllerWindowReference>,
    {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CreateCoreWebView2ControllerAsync)(
                windows_core::Interface::as_raw(self),
                parentwindow.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub(crate) fn CreateWebResourceResponse<P0>(
        &self,
        content: P0,
        statuscode: i32,
        reasonphrase: &str,
        headers: &str,
    ) -> windows_core::Result<CoreWebView2WebResourceResponse>
    where
        P0: windows_core::Param<IRandomAccessStream>,
    {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CreateWebResourceResponse)(
                windows_core::Interface::as_raw(self),
                content.param().abi(),
                statuscode,
                core::mem::transmute_copy(&windows_core::HSTRING::from(reasonphrase)),
                core::mem::transmute_copy(&windows_core::HSTRING::from(headers)),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
}
#[repr(C)]
pub struct ICoreWebView2Environment_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub BrowserVersionString: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub NewBrowserVersionAvailable: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveNewBrowserVersionAvailable:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
    pub CreateCoreWebView2ControllerAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub CreateWebResourceResponse: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        i32,
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2Environment10,
    ICoreWebView2Environment10_Vtbl,
    0xc224e69c_1efd_5ecc_adc8_2b52e7b97ce5
);
impl ICoreWebView2Environment10 {
    pub(crate) fn CreateCoreWebView2ControllerOptions(
        &self,
    ) -> windows_core::Result<CoreWebView2ControllerOptions> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CreateCoreWebView2ControllerOptions)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
}
#[repr(C)]
pub struct ICoreWebView2Environment10_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub CreateCoreWebView2ControllerOptions: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    )
        -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2Environment11,
    ICoreWebView2Environment11_Vtbl,
    0xda23d64c_8b61_5b6c_8581_f6a688abd7cd
);
impl ICoreWebView2Environment11 {
    pub(crate) fn FailureReportFolderPath(&self) -> windows_core::Result<String> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).FailureReportFolderPath)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| {
                let hstring: windows_core::HSTRING = core::mem::transmute(result__);
                hstring.to_string_lossy()
            })
        }
    }
}
#[repr(C)]
pub struct ICoreWebView2Environment11_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub FailureReportFolderPath: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2Environment12,
    ICoreWebView2Environment12_Vtbl,
    0x82531ddb_be63_5254_812f_880d9f0ec54e
);
impl ICoreWebView2Environment12 {
    pub(crate) fn CreateSharedBuffer(
        &self,
        size: u64,
    ) -> windows_core::Result<CoreWebView2SharedBuffer> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CreateSharedBuffer)(
                windows_core::Interface::as_raw(self),
                size,
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
}
#[repr(C)]
pub struct ICoreWebView2Environment12_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub CreateSharedBuffer: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        u64,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2Environment13,
    ICoreWebView2Environment13_Vtbl,
    0x22c97f2f_8a28_5794_941c_a25bcc3cf47e
);
impl ICoreWebView2Environment13 {
    pub(crate) fn GetProcessExtendedInfosAsync(
        &self,
    ) -> windows_core::Result<
        windows_future::IAsyncOperation<
            windows_collections::IVectorView<CoreWebView2ProcessExtendedInfo>,
        >,
    > {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).GetProcessExtendedInfosAsync)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
}
#[repr(C)]
pub struct ICoreWebView2Environment13_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub GetProcessExtendedInfosAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2Environment14,
    ICoreWebView2Environment14_Vtbl,
    0x39f9505f_0d1f_5284_9fa9_9dbd818973fa
);
impl ICoreWebView2Environment14 {
    pub(crate) fn CreateWebFileSystemFileHandle(
        &self,
        path: &str,
        permission: CoreWebView2FileSystemHandlePermission,
    ) -> windows_core::Result<CoreWebView2FileSystemHandle> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CreateWebFileSystemFileHandle)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(&windows_core::HSTRING::from(path)),
                permission,
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub(crate) fn CreateWebFileSystemDirectoryHandle(
        &self,
        path: &str,
        permission: CoreWebView2FileSystemHandlePermission,
    ) -> windows_core::Result<CoreWebView2FileSystemHandle> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CreateWebFileSystemDirectoryHandle)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(&windows_core::HSTRING::from(path)),
                permission,
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
}
#[repr(C)]
pub struct ICoreWebView2Environment14_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub CreateWebFileSystemFileHandle: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        CoreWebView2FileSystemHandlePermission,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub CreateWebFileSystemDirectoryHandle: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        CoreWebView2FileSystemHandlePermission,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2Environment15,
    ICoreWebView2Environment15_Vtbl,
    0x37b49c50_b262_5563_a5ed_ae60182495c0
);
impl ICoreWebView2Environment15 {
    pub(crate) fn CreateFindOptions(&self) -> windows_core::Result<CoreWebView2FindOptions> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CreateFindOptions)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
}
#[repr(C)]
pub struct ICoreWebView2Environment15_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub CreateFindOptions: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2Environment16,
    ICoreWebView2Environment16_Vtbl,
    0x23e9a14b_937f_55ee_a7a8_9ddf33c29288
);
impl ICoreWebView2Environment16 {
    pub(crate) fn CreateDiagnosticMonitor(
        &self,
    ) -> windows_core::Result<CoreWebView2DiagnosticMonitor> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CreateDiagnosticMonitor)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
}
#[repr(C)]
pub struct ICoreWebView2Environment16_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub CreateDiagnosticMonitor: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2Environment2,
    ICoreWebView2Environment2_Vtbl,
    0x0b634668_1017_5fc7_9921_f1f51866a8c0
);
impl ICoreWebView2Environment2 {
    pub(crate) fn CreateWebResourceRequest<P2>(
        &self,
        uri: &str,
        method: &str,
        postdata: P2,
        headers: &str,
    ) -> windows_core::Result<CoreWebView2WebResourceRequest>
    where
        P2: windows_core::Param<IRandomAccessStream>,
    {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CreateWebResourceRequest)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(&windows_core::HSTRING::from(uri)),
                core::mem::transmute_copy(&windows_core::HSTRING::from(method)),
                postdata.param().abi(),
                core::mem::transmute_copy(&windows_core::HSTRING::from(headers)),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
}
#[repr(C)]
pub struct ICoreWebView2Environment2_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub CreateWebResourceRequest: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2Environment3,
    ICoreWebView2Environment3_Vtbl,
    0x5e33f46c_c0b9_5126_8840_17f9c11b3a8a
);
impl ICoreWebView2Environment3 {
    pub(crate) fn CreateCoreWebView2CompositionControllerAsync<P0>(
        &self,
        parentwindow: P0,
    ) -> windows_core::Result<windows_future::IAsyncOperation<CoreWebView2CompositionController>>
    where
        P0: windows_core::Param<CoreWebView2ControllerWindowReference>,
    {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CreateCoreWebView2CompositionControllerAsync)(
                windows_core::Interface::as_raw(self),
                parentwindow.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub(crate) fn CreateCoreWebView2PointerInfo(
        &self,
    ) -> windows_core::Result<CoreWebView2PointerInfo> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CreateCoreWebView2PointerInfo)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
}
#[repr(C)]
pub struct ICoreWebView2Environment3_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub CreateCoreWebView2CompositionControllerAsync:
        unsafe extern "system" fn(
            *mut core::ffi::c_void,
            *mut core::ffi::c_void,
            *mut *mut core::ffi::c_void,
        ) -> windows_core::HRESULT,
    pub CreateCoreWebView2PointerInfo: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2Environment4,
    ICoreWebView2Environment4_Vtbl,
    0x6db697da_eebd_5818_8790_1fe57ef319e2
);
#[repr(C)]
pub struct ICoreWebView2Environment4_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2Environment5,
    ICoreWebView2Environment5_Vtbl,
    0xf33399af_e4d3_59dc_ac38_8397aadcedb1
);
impl ICoreWebView2Environment5 {
    pub(crate) fn BrowserProcessExited<F>(
        &self,
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(
                windows_core::Ref<CoreWebView2Environment>,
                windows_core::Ref<CoreWebView2BrowserProcessExitedEventArgs>,
            ) + Send
            + Sync
            + 'static,
    {
        let handler: TypedEventHandler<
            CoreWebView2Environment,
            CoreWebView2BrowserProcessExitedEventArgs,
        > = {
            let com = windows_core::imp::DelegateBox::<
                TypedEventHandler<
                    CoreWebView2Environment,
                    CoreWebView2BrowserProcessExitedEventArgs,
                >,
                F,
            >::new(
                &TypedEventHandlerBox::<
                    CoreWebView2Environment,
                    CoreWebView2BrowserProcessExitedEventArgs,
                    F,
                >::VTABLE,
                handler,
            );
            unsafe { core::mem::transmute(windows_core::imp::box_new(com)) }
        };
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self).BrowserProcessExited)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemoveBrowserProcessExited,
            ))
        }
    }
}
#[repr(C)]
pub struct ICoreWebView2Environment5_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub BrowserProcessExited: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveBrowserProcessExited:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2Environment6,
    ICoreWebView2Environment6_Vtbl,
    0x965d538f_5958_5d98_8972_f622021df402
);
impl ICoreWebView2Environment6 {
    pub(crate) fn CreatePrintSettings(&self) -> windows_core::Result<CoreWebView2PrintSettings> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CreatePrintSettings)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
}
#[repr(C)]
pub struct ICoreWebView2Environment6_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub CreatePrintSettings: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2Environment7,
    ICoreWebView2Environment7_Vtbl,
    0xe1f44fe2_fc54_5383_a383_c87e1da96b83
);
impl ICoreWebView2Environment7 {
    pub(crate) fn UserDataFolder(&self) -> windows_core::Result<String> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).UserDataFolder)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| {
                let hstring: windows_core::HSTRING = core::mem::transmute(result__);
                hstring.to_string_lossy()
            })
        }
    }
}
#[repr(C)]
pub struct ICoreWebView2Environment7_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub UserDataFolder: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2Environment8,
    ICoreWebView2Environment8_Vtbl,
    0xdb67c807_d0db_5980_a3a9_75ef8f63d6f6
);
impl ICoreWebView2Environment8 {
    pub(crate) fn ProcessInfosChanged<F>(
        &self,
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(
                windows_core::Ref<CoreWebView2Environment>,
                windows_core::Ref<windows_core::IInspectable>,
            ) + Send
            + Sync
            + 'static,
    {
        let handler: TypedEventHandler<CoreWebView2Environment, windows_core::IInspectable> = {
            let com = windows_core::imp::DelegateBox::< TypedEventHandler < CoreWebView2Environment , windows_core::IInspectable > , F >::new (& TypedEventHandlerBox::< CoreWebView2Environment , windows_core::IInspectable , F >::VTABLE , handler) ;
            unsafe { core::mem::transmute(windows_core::imp::box_new(com)) }
        };
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self).ProcessInfosChanged)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemoveProcessInfosChanged,
            ))
        }
    }
    pub(crate) fn GetProcessInfos(
        &self,
    ) -> windows_core::Result<windows_collections::IVectorView<CoreWebView2ProcessInfo>> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).GetProcessInfos)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
}
#[repr(C)]
pub struct ICoreWebView2Environment8_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub ProcessInfosChanged: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveProcessInfosChanged:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
    pub GetProcessInfos: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2Environment9,
    ICoreWebView2Environment9_Vtbl,
    0xc8213ec7_7dc9_5468_a88b_15c6b7144478
);
impl ICoreWebView2Environment9 {
    pub(crate) fn CreateContextMenuItem<P1>(
        &self,
        label: &str,
        iconstream: P1,
        kind: CoreWebView2ContextMenuItemKind,
    ) -> windows_core::Result<CoreWebView2ContextMenuItem>
    where
        P1: windows_core::Param<IRandomAccessStream>,
    {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CreateContextMenuItem)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(&windows_core::HSTRING::from(label)),
                iconstream.param().abi(),
                kind,
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
}
#[repr(C)]
pub struct ICoreWebView2Environment9_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub CreateContextMenuItem: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        CoreWebView2ContextMenuItemKind,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2EnvironmentOptions,
    ICoreWebView2EnvironmentOptions_Vtbl,
    0x25d6dc39_0062_5735_8b09_a6f535f19e97
);
impl ICoreWebView2EnvironmentOptions {
    pub(crate) fn AdditionalBrowserArguments(&self) -> windows_core::Result<String> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).AdditionalBrowserArguments)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| {
                let hstring: windows_core::HSTRING = core::mem::transmute(result__);
                hstring.to_string_lossy()
            })
        }
    }
    pub(crate) fn SetAdditionalBrowserArguments(&self, value: &str) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetAdditionalBrowserArguments)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(&windows_core::HSTRING::from(value)),
            )
            .ok()
        }
    }
    pub(crate) fn Language(&self) -> windows_core::Result<String> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Language)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| {
                let hstring: windows_core::HSTRING = core::mem::transmute(result__);
                hstring.to_string_lossy()
            })
        }
    }
    pub(crate) fn SetLanguage(&self, value: &str) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetLanguage)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(&windows_core::HSTRING::from(value)),
            )
            .ok()
        }
    }
    pub(crate) fn TargetCompatibleBrowserVersion(&self) -> windows_core::Result<String> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).TargetCompatibleBrowserVersion)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| {
                let hstring: windows_core::HSTRING = core::mem::transmute(result__);
                hstring.to_string_lossy()
            })
        }
    }
    pub(crate) fn SetTargetCompatibleBrowserVersion(
        &self,
        value: &str,
    ) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetTargetCompatibleBrowserVersion)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(&windows_core::HSTRING::from(value)),
            )
            .ok()
        }
    }
    pub(crate) fn AllowSingleSignOnUsingOSPrimaryAccount(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).AllowSingleSignOnUsingOSPrimaryAccount)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub(crate) fn SetAllowSingleSignOnUsingOSPrimaryAccount(
        &self,
        value: bool,
    ) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetAllowSingleSignOnUsingOSPrimaryAccount)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
}
#[repr(C)]
pub struct ICoreWebView2EnvironmentOptions_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub AdditionalBrowserArguments: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub SetAdditionalBrowserArguments: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Language: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub SetLanguage: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub TargetCompatibleBrowserVersion: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub SetTargetCompatibleBrowserVersion: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub AllowSingleSignOnUsingOSPrimaryAccount:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetAllowSingleSignOnUsingOSPrimaryAccount:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2EnvironmentOptions2,
    ICoreWebView2EnvironmentOptions2_Vtbl,
    0xe77350fb_77a1_56f7_be95_eb7f8a7a3072
);
impl ICoreWebView2EnvironmentOptions2 {
    pub(crate) fn ExclusiveUserDataFolderAccess(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ExclusiveUserDataFolderAccess)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub(crate) fn SetExclusiveUserDataFolderAccess(&self, value: bool) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetExclusiveUserDataFolderAccess)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
}
#[repr(C)]
pub struct ICoreWebView2EnvironmentOptions2_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub ExclusiveUserDataFolderAccess:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetExclusiveUserDataFolderAccess:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2EnvironmentOptions3,
    ICoreWebView2EnvironmentOptions3_Vtbl,
    0x48ab919d_2444_5e8c_a6f6_aba840d6c5ff
);
impl ICoreWebView2EnvironmentOptions3 {
    pub(crate) fn IsCustomCrashReportingEnabled(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).IsCustomCrashReportingEnabled)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub(crate) fn SetIsCustomCrashReportingEnabled(&self, value: bool) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetIsCustomCrashReportingEnabled)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
}
#[repr(C)]
pub struct ICoreWebView2EnvironmentOptions3_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub IsCustomCrashReportingEnabled:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetIsCustomCrashReportingEnabled:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2EnvironmentOptions4,
    ICoreWebView2EnvironmentOptions4_Vtbl,
    0xa2cb850f_cd14_5a7d_9c98_53fd51ec9858
);
#[repr(C)]
pub struct ICoreWebView2EnvironmentOptions4_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2EnvironmentOptions5,
    ICoreWebView2EnvironmentOptions5_Vtbl,
    0x36b1ca6c_e06c_5050_8ef9_247c5a7aa9c9
);
impl ICoreWebView2EnvironmentOptions5 {
    pub(crate) fn EnableTrackingPrevention(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).EnableTrackingPrevention)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub(crate) fn SetEnableTrackingPrevention(&self, value: bool) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetEnableTrackingPrevention)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
}
#[repr(C)]
pub struct ICoreWebView2EnvironmentOptions5_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub EnableTrackingPrevention:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetEnableTrackingPrevention:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2EnvironmentOptions6,
    ICoreWebView2EnvironmentOptions6_Vtbl,
    0xeb5b14c2_6f05_514e_b19a_76744d1ce684
);
impl ICoreWebView2EnvironmentOptions6 {
    pub(crate) fn AreBrowserExtensionsEnabled(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).AreBrowserExtensionsEnabled)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub(crate) fn SetAreBrowserExtensionsEnabled(&self, value: bool) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetAreBrowserExtensionsEnabled)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
}
#[repr(C)]
pub struct ICoreWebView2EnvironmentOptions6_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub AreBrowserExtensionsEnabled:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetAreBrowserExtensionsEnabled:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2EnvironmentOptions7,
    ICoreWebView2EnvironmentOptions7_Vtbl,
    0x7447b9ed_a60d_5af8_ab2a_56c544bc356a
);
impl ICoreWebView2EnvironmentOptions7 {
    pub(crate) fn ChannelSearchKind(&self) -> windows_core::Result<CoreWebView2ChannelSearchKind> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ChannelSearchKind)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub(crate) fn SetChannelSearchKind(
        &self,
        value: CoreWebView2ChannelSearchKind,
    ) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetChannelSearchKind)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub(crate) fn ReleaseChannels(&self) -> windows_core::Result<CoreWebView2ReleaseChannels> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ReleaseChannels)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub(crate) fn SetReleaseChannels(
        &self,
        value: CoreWebView2ReleaseChannels,
    ) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetReleaseChannels)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
}
#[repr(C)]
pub struct ICoreWebView2EnvironmentOptions7_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub ChannelSearchKind: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut CoreWebView2ChannelSearchKind,
    ) -> windows_core::HRESULT,
    pub SetChannelSearchKind: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        CoreWebView2ChannelSearchKind,
    ) -> windows_core::HRESULT,
    pub ReleaseChannels: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut CoreWebView2ReleaseChannels,
    ) -> windows_core::HRESULT,
    pub SetReleaseChannels: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        CoreWebView2ReleaseChannels,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2EnvironmentOptions8,
    ICoreWebView2EnvironmentOptions8_Vtbl,
    0xf143e9d2_2669_5b6a_8f88_7b05c9e1ef4d
);
impl ICoreWebView2EnvironmentOptions8 {
    pub(crate) fn ScrollBarStyle(&self) -> windows_core::Result<CoreWebView2ScrollbarStyle> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ScrollBarStyle)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub(crate) fn SetScrollBarStyle(
        &self,
        value: CoreWebView2ScrollbarStyle,
    ) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetScrollBarStyle)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
}
#[repr(C)]
pub struct ICoreWebView2EnvironmentOptions8_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub ScrollBarStyle: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut CoreWebView2ScrollbarStyle,
    ) -> windows_core::HRESULT,
    pub SetScrollBarStyle: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        CoreWebView2ScrollbarStyle,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2EnvironmentOptions_Manual,
    ICoreWebView2EnvironmentOptions_Manual_Vtbl,
    0x1f104443_ea93_5a37_b791_34e6a31172ed
);
#[repr(C)]
pub struct ICoreWebView2EnvironmentOptions_Manual_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2EnvironmentOptions_Manual3,
    ICoreWebView2EnvironmentOptions_Manual3_Vtbl,
    0x665e9c11_ca1b_5255_a6f5_d741ac39e18f
);
impl ICoreWebView2EnvironmentOptions_Manual3 {
    pub(crate) fn CustomSchemeRegistrations(
        &self,
    ) -> windows_core::Result<windows_collections::IVector<CoreWebView2CustomSchemeRegistration>>
    {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CustomSchemeRegistrations)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub(crate) fn SetCustomSchemeRegistrations<P0>(&self, value: P0) -> windows_core::Result<()>
    where
        P0: windows_core::Param<windows_collections::IVector<CoreWebView2CustomSchemeRegistration>>,
    {
        unsafe {
            (windows_core::Interface::vtable(self).SetCustomSchemeRegistrations)(
                windows_core::Interface::as_raw(self),
                value.param().abi(),
            )
            .ok()
        }
    }
}
#[repr(C)]
pub struct ICoreWebView2EnvironmentOptions_Manual3_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub CustomSchemeRegistrations: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub SetCustomSchemeRegistrations: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2EnvironmentStatics,
    ICoreWebView2EnvironmentStatics_Vtbl,
    0x0e33f804_f20b_5635_8491_162aaa27517b
);
#[repr(C)]
pub struct ICoreWebView2EnvironmentStatics_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub CreateAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub CreateWithOptionsAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub GetAvailableBrowserVersionString: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub GetAvailableBrowserVersionString2: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub CompareBrowserVersionString: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i32,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2EnvironmentStatics2,
    ICoreWebView2EnvironmentStatics2_Vtbl,
    0xdcba13e4_ee49_5860_8499_c49161a7d8ce
);
#[repr(C)]
pub struct ICoreWebView2EnvironmentStatics2_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub GetAvailableBrowserVersionStringWithOptions:
        unsafe extern "system" fn(
            *mut core::ffi::c_void,
            *mut core::ffi::c_void,
            *mut core::ffi::c_void,
            *mut *mut core::ffi::c_void,
        ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2Environment_Manual,
    ICoreWebView2Environment_Manual_Vtbl,
    0xf51cfabe_73ad_5635_a935_6386aef9238e
);
impl ICoreWebView2Environment_Manual {
    pub(crate) fn CreateCoreWebView2ControllerAsync<P0, P1>(
        &self,
        parentwindow: P0,
        options: P1,
    ) -> windows_core::Result<windows_future::IAsyncOperation<CoreWebView2Controller>>
    where
        P0: windows_core::Param<CoreWebView2ControllerWindowReference>,
        P1: windows_core::Param<CoreWebView2ControllerOptions>,
    {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CreateCoreWebView2ControllerAsync)(
                windows_core::Interface::as_raw(self),
                parentwindow.param().abi(),
                options.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub(crate) fn CreateCoreWebView2CompositionControllerAsync<P0, P1>(
        &self,
        parentwindow: P0,
        options: P1,
    ) -> windows_core::Result<windows_future::IAsyncOperation<CoreWebView2CompositionController>>
    where
        P0: windows_core::Param<CoreWebView2ControllerWindowReference>,
        P1: windows_core::Param<CoreWebView2ControllerOptions>,
    {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CreateCoreWebView2CompositionControllerAsync)(
                windows_core::Interface::as_raw(self),
                parentwindow.param().abi(),
                options.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
}
#[repr(C)]
pub struct ICoreWebView2Environment_Manual_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub CreateCoreWebView2ControllerAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub CreateCoreWebView2CompositionControllerAsync:
        unsafe extern "system" fn(
            *mut core::ffi::c_void,
            *mut core::ffi::c_void,
            *mut core::ffi::c_void,
            *mut *mut core::ffi::c_void,
        ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2ExecuteScriptResult,
    ICoreWebView2ExecuteScriptResult_Vtbl,
    0x9bef80f9_580c_56a0_8db9_75ec792c8421
);
#[repr(C)]
pub struct ICoreWebView2ExecuteScriptResult_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2FileSystemHandle,
    ICoreWebView2FileSystemHandle_Vtbl,
    0x241cb4c8_0021_5f72_8bf2_e141dce4c151
);
#[repr(C)]
pub struct ICoreWebView2FileSystemHandle_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2Find,
    ICoreWebView2Find_Vtbl,
    0xd9afbd37_aeb2_5109_bb8f_6ff27cf9d279
);
#[repr(C)]
pub struct ICoreWebView2Find_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2FindOptions,
    ICoreWebView2FindOptions_Vtbl,
    0x157b920b_e1dc_5792_8a21_26a1c882c3f6
);
#[repr(C)]
pub struct ICoreWebView2FindOptions_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2FrameCreatedEventArgs,
    ICoreWebView2FrameCreatedEventArgs_Vtbl,
    0x527b01b8_fc6d_5543_8dce_96cdfdb32c81
);
#[repr(C)]
pub struct ICoreWebView2FrameCreatedEventArgs_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2FrameInfo,
    ICoreWebView2FrameInfo_Vtbl,
    0xf9b82e06_73f3_513b_bc2c_445ddedba976
);
#[repr(C)]
pub struct ICoreWebView2FrameInfo_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2LaunchingExternalUriSchemeEventArgs,
    ICoreWebView2LaunchingExternalUriSchemeEventArgs_Vtbl,
    0x6ab44f8d_ec6a_56a1_ae3c_9c55dff6cbc6
);
#[repr(C)]
pub struct ICoreWebView2LaunchingExternalUriSchemeEventArgs_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2MoveFocusRequestedEventArgs,
    ICoreWebView2MoveFocusRequestedEventArgs_Vtbl,
    0x2e29103b_ecdd_5c1d_b288_3f066d608919
);
#[repr(C)]
pub struct ICoreWebView2MoveFocusRequestedEventArgs_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2NavigationCompletedEventArgs,
    ICoreWebView2NavigationCompletedEventArgs_Vtbl,
    0x4865e238_036a_5664_95a3_447ec44cf498
);
impl ICoreWebView2NavigationCompletedEventArgs {
    pub(crate) fn IsSuccess(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).IsSuccess)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub(crate) fn WebErrorStatus(&self) -> windows_core::Result<CoreWebView2WebErrorStatus> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).WebErrorStatus)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub(crate) fn NavigationId(&self) -> windows_core::Result<u64> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).NavigationId)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
}
#[repr(C)]
pub struct ICoreWebView2NavigationCompletedEventArgs_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub IsSuccess:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub WebErrorStatus: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut CoreWebView2WebErrorStatus,
    ) -> windows_core::HRESULT,
    pub NavigationId:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut u64) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2NavigationCompletedEventArgs2,
    ICoreWebView2NavigationCompletedEventArgs2_Vtbl,
    0x6e4d3c33_a6e2_5896_90c5_68b4b5e55b40
);
impl ICoreWebView2NavigationCompletedEventArgs2 {
    pub(crate) fn HttpStatusCode(&self) -> windows_core::Result<i32> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).HttpStatusCode)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
}
#[repr(C)]
pub struct ICoreWebView2NavigationCompletedEventArgs2_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub HttpStatusCode:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut i32) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2NavigationStartingEventArgs,
    ICoreWebView2NavigationStartingEventArgs_Vtbl,
    0x548d23d3_fea3_5616_bd05_ae08066c86d3
);
#[repr(C)]
pub struct ICoreWebView2NavigationStartingEventArgs_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2NewWindowRequestedEventArgs,
    ICoreWebView2NewWindowRequestedEventArgs_Vtbl,
    0xe6e013ba_aec8_532e_9ac9_1590af7b25ec
);
#[repr(C)]
pub struct ICoreWebView2NewWindowRequestedEventArgs_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2NotificationReceivedEventArgs,
    ICoreWebView2NotificationReceivedEventArgs_Vtbl,
    0x9416a036_5e06_57cb_8bbb_7f6ea1dc9a3d
);
#[repr(C)]
pub struct ICoreWebView2NotificationReceivedEventArgs_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2PermissionRequestedEventArgs,
    ICoreWebView2PermissionRequestedEventArgs_Vtbl,
    0x118bdd9b_cef1_5910_929e_c1a321328239
);
#[repr(C)]
pub struct ICoreWebView2PermissionRequestedEventArgs_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2PointerInfo,
    ICoreWebView2PointerInfo_Vtbl,
    0xc3860e0d_c018_5a84_bc06_9f8f7b275dff
);
#[repr(C)]
pub struct ICoreWebView2PointerInfo_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2PrintSettings,
    ICoreWebView2PrintSettings_Vtbl,
    0x9c75c8c0_ef3d_58a8_9a8c_18eed9fd0f16
);
#[repr(C)]
pub struct ICoreWebView2PrintSettings_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2PrivatePartial,
    ICoreWebView2PrivatePartial_Vtbl,
    0x2850f27c_0c9d_5cdc_b356_18f5b97d9fcf
);
#[repr(C)]
pub struct ICoreWebView2PrivatePartial_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2PrivatePartialController,
    ICoreWebView2PrivatePartialController_Vtbl,
    0x527f6678_8629_5c2a_bc3b_8d5c95e2b9bc
);
impl ICoreWebView2PrivatePartialController {
    pub(crate) fn IsBrowserHitTransparent(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).IsBrowserHitTransparent)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
}
#[repr(C)]
pub struct ICoreWebView2PrivatePartialController_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub IsBrowserHitTransparent:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2ProcessExtendedInfo,
    ICoreWebView2ProcessExtendedInfo_Vtbl,
    0x60e9238b_621d_57e8_b670_74382b2380a7
);
#[repr(C)]
pub struct ICoreWebView2ProcessExtendedInfo_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2ProcessFailedEventArgs,
    ICoreWebView2ProcessFailedEventArgs_Vtbl,
    0x25a8f8c9_d944_539d_afa3_24172b48ef47
);
impl ICoreWebView2ProcessFailedEventArgs {
    pub(crate) fn ProcessFailedKind(&self) -> windows_core::Result<CoreWebView2ProcessFailedKind> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ProcessFailedKind)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
}
#[repr(C)]
pub struct ICoreWebView2ProcessFailedEventArgs_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub ProcessFailedKind: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut CoreWebView2ProcessFailedKind,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2ProcessFailedEventArgs2,
    ICoreWebView2ProcessFailedEventArgs2_Vtbl,
    0xc5d9c952_b456_5dc7_9f76_fde967484af5
);
impl ICoreWebView2ProcessFailedEventArgs2 {
    pub(crate) fn Reason(&self) -> windows_core::Result<CoreWebView2ProcessFailedReason> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Reason)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub(crate) fn ExitCode(&self) -> windows_core::Result<i32> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ExitCode)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub(crate) fn ProcessDescription(&self) -> windows_core::Result<String> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ProcessDescription)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| {
                let hstring: windows_core::HSTRING = core::mem::transmute(result__);
                hstring.to_string_lossy()
            })
        }
    }
    pub(crate) fn FrameInfosForFailedProcess(
        &self,
    ) -> windows_core::Result<windows_collections::IVectorView<CoreWebView2FrameInfo>> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).FrameInfosForFailedProcess)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
}
#[repr(C)]
pub struct ICoreWebView2ProcessFailedEventArgs2_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Reason: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut CoreWebView2ProcessFailedReason,
    ) -> windows_core::HRESULT,
    pub ExitCode:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut i32) -> windows_core::HRESULT,
    pub ProcessDescription: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub FrameInfosForFailedProcess: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2ProcessFailedEventArgs3,
    ICoreWebView2ProcessFailedEventArgs3_Vtbl,
    0xd129a419_adae_5c3c_8fce_5592994e9cd3
);
impl ICoreWebView2ProcessFailedEventArgs3 {
    pub(crate) fn FailureSourceModulePath(&self) -> windows_core::Result<String> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).FailureSourceModulePath)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| {
                let hstring: windows_core::HSTRING = core::mem::transmute(result__);
                hstring.to_string_lossy()
            })
        }
    }
}
#[repr(C)]
pub struct ICoreWebView2ProcessFailedEventArgs3_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub FailureSourceModulePath: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2ProcessFailedEventArgs4,
    ICoreWebView2ProcessFailedEventArgs4_Vtbl,
    0x4bc601b4_378f_5439_8e3b_a219c7374331
);
impl ICoreWebView2ProcessFailedEventArgs4 {
    pub(crate) fn CrashReport(&self) -> windows_core::Result<CoreWebView2CrashReport> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CrashReport)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
}
#[repr(C)]
pub struct ICoreWebView2ProcessFailedEventArgs4_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub CrashReport: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2ProcessInfo,
    ICoreWebView2ProcessInfo_Vtbl,
    0xb6ec37e1_23eb_5924_b346_e837890aa9d5
);
#[repr(C)]
pub struct ICoreWebView2ProcessInfo_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2Profile,
    ICoreWebView2Profile_Vtbl,
    0xd4bdd25c_a2db_5c03_9659_abdeb9793621
);
#[repr(C)]
pub struct ICoreWebView2Profile_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2SaveAsUIShowingEventArgs,
    ICoreWebView2SaveAsUIShowingEventArgs_Vtbl,
    0xcc39a250_2b4c_5608_9097_c59b8a8231b9
);
#[repr(C)]
pub struct ICoreWebView2SaveAsUIShowingEventArgs_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2SaveFileSecurityCheckStartingEventArgs,
    ICoreWebView2SaveFileSecurityCheckStartingEventArgs_Vtbl,
    0x6f6b50ff_3eae_5c4c_a29f_6fce822a04e0
);
#[repr(C)]
pub struct ICoreWebView2SaveFileSecurityCheckStartingEventArgs_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2ScreenCaptureStartingEventArgs,
    ICoreWebView2ScreenCaptureStartingEventArgs_Vtbl,
    0x35f0e2bb_94b0_5be7_b633_f87244e38bfe
);
#[repr(C)]
pub struct ICoreWebView2ScreenCaptureStartingEventArgs_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2ScriptDialogOpeningEventArgs,
    ICoreWebView2ScriptDialogOpeningEventArgs_Vtbl,
    0xa4315212_c7eb_568a_86e4_c61e31ba6cda
);
#[repr(C)]
pub struct ICoreWebView2ScriptDialogOpeningEventArgs_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2ServerCertificateErrorDetectedEventArgs,
    ICoreWebView2ServerCertificateErrorDetectedEventArgs_Vtbl,
    0x90fdc703_5a9e_56f6_a422_7c114c736420
);
#[repr(C)]
pub struct ICoreWebView2ServerCertificateErrorDetectedEventArgs_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2Settings,
    ICoreWebView2Settings_Vtbl,
    0x003b325e_74cd_52dd_8024_ebb8be38e48e
);
impl ICoreWebView2Settings {
    pub(crate) fn IsScriptEnabled(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).IsScriptEnabled)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub(crate) fn SetIsScriptEnabled(&self, value: bool) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetIsScriptEnabled)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub(crate) fn IsWebMessageEnabled(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).IsWebMessageEnabled)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub(crate) fn SetIsWebMessageEnabled(&self, value: bool) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetIsWebMessageEnabled)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub(crate) fn AreDefaultScriptDialogsEnabled(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).AreDefaultScriptDialogsEnabled)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub(crate) fn SetAreDefaultScriptDialogsEnabled(
        &self,
        value: bool,
    ) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetAreDefaultScriptDialogsEnabled)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub(crate) fn IsStatusBarEnabled(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).IsStatusBarEnabled)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub(crate) fn SetIsStatusBarEnabled(&self, value: bool) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetIsStatusBarEnabled)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub(crate) fn AreDevToolsEnabled(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).AreDevToolsEnabled)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub(crate) fn SetAreDevToolsEnabled(&self, value: bool) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetAreDevToolsEnabled)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub(crate) fn AreDefaultContextMenusEnabled(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).AreDefaultContextMenusEnabled)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub(crate) fn SetAreDefaultContextMenusEnabled(&self, value: bool) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetAreDefaultContextMenusEnabled)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub(crate) fn AreHostObjectsAllowed(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).AreHostObjectsAllowed)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub(crate) fn SetAreHostObjectsAllowed(&self, value: bool) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetAreHostObjectsAllowed)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub(crate) fn IsZoomControlEnabled(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).IsZoomControlEnabled)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub(crate) fn SetIsZoomControlEnabled(&self, value: bool) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetIsZoomControlEnabled)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub(crate) fn IsBuiltInErrorPageEnabled(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).IsBuiltInErrorPageEnabled)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub(crate) fn SetIsBuiltInErrorPageEnabled(&self, value: bool) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetIsBuiltInErrorPageEnabled)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
}
#[repr(C)]
pub struct ICoreWebView2Settings_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub IsScriptEnabled:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetIsScriptEnabled:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
    pub IsWebMessageEnabled:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetIsWebMessageEnabled:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
    pub AreDefaultScriptDialogsEnabled:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetAreDefaultScriptDialogsEnabled:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
    pub IsStatusBarEnabled:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetIsStatusBarEnabled:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
    pub AreDevToolsEnabled:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetAreDevToolsEnabled:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
    pub AreDefaultContextMenusEnabled:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetAreDefaultContextMenusEnabled:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
    pub AreHostObjectsAllowed:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetAreHostObjectsAllowed:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
    pub IsZoomControlEnabled:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetIsZoomControlEnabled:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
    pub IsBuiltInErrorPageEnabled:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetIsBuiltInErrorPageEnabled:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2Settings2,
    ICoreWebView2Settings2_Vtbl,
    0x377d3480_fdb2_56e7_bade_507d352887e9
);
impl ICoreWebView2Settings2 {
    pub(crate) fn UserAgent(&self) -> windows_core::Result<String> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).UserAgent)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| {
                let hstring: windows_core::HSTRING = core::mem::transmute(result__);
                hstring.to_string_lossy()
            })
        }
    }
    pub(crate) fn SetUserAgent(&self, value: &str) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetUserAgent)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(&windows_core::HSTRING::from(value)),
            )
            .ok()
        }
    }
}
#[repr(C)]
pub struct ICoreWebView2Settings2_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub UserAgent: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub SetUserAgent: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2Settings3,
    ICoreWebView2Settings3_Vtbl,
    0x52200f01_5309_5b2e_a03c_3d2677591940
);
impl ICoreWebView2Settings3 {
    pub(crate) fn AreBrowserAcceleratorKeysEnabled(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).AreBrowserAcceleratorKeysEnabled)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub(crate) fn SetAreBrowserAcceleratorKeysEnabled(
        &self,
        value: bool,
    ) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetAreBrowserAcceleratorKeysEnabled)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
}
#[repr(C)]
pub struct ICoreWebView2Settings3_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub AreBrowserAcceleratorKeysEnabled:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetAreBrowserAcceleratorKeysEnabled:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2Settings4,
    ICoreWebView2Settings4_Vtbl,
    0xd6a955f0_daef_5a6a_a6f6_c72f0ede7620
);
impl ICoreWebView2Settings4 {
    pub(crate) fn IsPasswordAutosaveEnabled(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).IsPasswordAutosaveEnabled)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub(crate) fn SetIsPasswordAutosaveEnabled(&self, value: bool) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetIsPasswordAutosaveEnabled)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub(crate) fn IsGeneralAutofillEnabled(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).IsGeneralAutofillEnabled)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub(crate) fn SetIsGeneralAutofillEnabled(&self, value: bool) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetIsGeneralAutofillEnabled)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
}
#[repr(C)]
pub struct ICoreWebView2Settings4_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub IsPasswordAutosaveEnabled:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetIsPasswordAutosaveEnabled:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
    pub IsGeneralAutofillEnabled:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetIsGeneralAutofillEnabled:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2Settings5,
    ICoreWebView2Settings5_Vtbl,
    0xafc42b23_4839_5d73_acf7_e0335631abf5
);
impl ICoreWebView2Settings5 {
    pub(crate) fn IsPinchZoomEnabled(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).IsPinchZoomEnabled)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub(crate) fn SetIsPinchZoomEnabled(&self, value: bool) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetIsPinchZoomEnabled)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
}
#[repr(C)]
pub struct ICoreWebView2Settings5_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub IsPinchZoomEnabled:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetIsPinchZoomEnabled:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2Settings6,
    ICoreWebView2Settings6_Vtbl,
    0x3fe4ae85_0540_5bf1_b4d9_99ec57aa64f5
);
impl ICoreWebView2Settings6 {
    pub(crate) fn IsSwipeNavigationEnabled(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).IsSwipeNavigationEnabled)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub(crate) fn SetIsSwipeNavigationEnabled(&self, value: bool) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetIsSwipeNavigationEnabled)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
}
#[repr(C)]
pub struct ICoreWebView2Settings6_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub IsSwipeNavigationEnabled:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetIsSwipeNavigationEnabled:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2Settings7,
    ICoreWebView2Settings7_Vtbl,
    0x688027cd_9f84_59e8_8d5c_91123df24b92
);
impl ICoreWebView2Settings7 {
    pub(crate) fn HiddenPdfToolbarItems(
        &self,
    ) -> windows_core::Result<CoreWebView2PdfToolbarItems> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).HiddenPdfToolbarItems)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub(crate) fn SetHiddenPdfToolbarItems(
        &self,
        value: CoreWebView2PdfToolbarItems,
    ) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetHiddenPdfToolbarItems)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
}
#[repr(C)]
pub struct ICoreWebView2Settings7_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub HiddenPdfToolbarItems: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut CoreWebView2PdfToolbarItems,
    ) -> windows_core::HRESULT,
    pub SetHiddenPdfToolbarItems: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        CoreWebView2PdfToolbarItems,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2Settings8,
    ICoreWebView2Settings8_Vtbl,
    0x956f1a8f_3198_5577_b250_7d91d17f7eed
);
impl ICoreWebView2Settings8 {
    pub(crate) fn IsReputationCheckingRequired(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).IsReputationCheckingRequired)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub(crate) fn SetIsReputationCheckingRequired(&self, value: bool) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetIsReputationCheckingRequired)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
}
#[repr(C)]
pub struct ICoreWebView2Settings8_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub IsReputationCheckingRequired:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetIsReputationCheckingRequired:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2Settings9,
    ICoreWebView2Settings9_Vtbl,
    0x4c346681_714d_5a3d_8105_2a7b80beeab5
);
impl ICoreWebView2Settings9 {
    pub(crate) fn IsNonClientRegionSupportEnabled(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).IsNonClientRegionSupportEnabled)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub(crate) fn SetIsNonClientRegionSupportEnabled(
        &self,
        value: bool,
    ) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetIsNonClientRegionSupportEnabled)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
}
#[repr(C)]
pub struct ICoreWebView2Settings9_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub IsNonClientRegionSupportEnabled:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetIsNonClientRegionSupportEnabled:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2Settings_Manual,
    ICoreWebView2Settings_Manual_Vtbl,
    0x0a538c87_e000_511c_87ca_ded3413d03da
);
impl ICoreWebView2Settings_Manual {
    pub(crate) fn HostObjectDispatchAdapter(
        &self,
    ) -> windows_core::Result<ICoreWebView2DispatchAdapter> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).HostObjectDispatchAdapter)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub(crate) fn SetHostObjectDispatchAdapter<P0>(&self, value: P0) -> windows_core::Result<()>
    where
        P0: windows_core::Param<ICoreWebView2DispatchAdapter>,
    {
        unsafe {
            (windows_core::Interface::vtable(self).SetHostObjectDispatchAdapter)(
                windows_core::Interface::as_raw(self),
                value.param().abi(),
            )
            .ok()
        }
    }
}
#[repr(C)]
pub struct ICoreWebView2Settings_Manual_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub HostObjectDispatchAdapter: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub SetHostObjectDispatchAdapter: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2SharedBuffer,
    ICoreWebView2SharedBuffer_Vtbl,
    0x2907cc84_f843_5959_8734_f871766f8f13
);
#[repr(C)]
pub struct ICoreWebView2SharedBuffer_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2SourceChangedEventArgs,
    ICoreWebView2SourceChangedEventArgs_Vtbl,
    0xca437b2c_6a18_5552_b749_b198f8cc34d9
);
#[repr(C)]
pub struct ICoreWebView2SourceChangedEventArgs_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2WebMessageReceivedEventArgs,
    ICoreWebView2WebMessageReceivedEventArgs_Vtbl,
    0xeb066159_b725_5d5b_adc8_f5d7b9290304
);
impl ICoreWebView2WebMessageReceivedEventArgs {
    pub(crate) fn Source(&self) -> windows_core::Result<String> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Source)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| {
                let hstring: windows_core::HSTRING = core::mem::transmute(result__);
                hstring.to_string_lossy()
            })
        }
    }
    pub(crate) fn WebMessageAsJson(&self) -> windows_core::Result<String> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).WebMessageAsJson)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| {
                let hstring: windows_core::HSTRING = core::mem::transmute(result__);
                hstring.to_string_lossy()
            })
        }
    }
    pub(crate) fn TryGetWebMessageAsString(&self) -> windows_core::Result<String> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).TryGetWebMessageAsString)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| {
                let hstring: windows_core::HSTRING = core::mem::transmute(result__);
                hstring.to_string_lossy()
            })
        }
    }
}
#[repr(C)]
pub struct ICoreWebView2WebMessageReceivedEventArgs_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Source: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub WebMessageAsJson: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub TryGetWebMessageAsString: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2WebMessageReceivedEventArgs2,
    ICoreWebView2WebMessageReceivedEventArgs2_Vtbl,
    0x71dc5fa0_08a0_5dea_9363_799df5021452
);
impl ICoreWebView2WebMessageReceivedEventArgs2 {
    pub(crate) fn AdditionalObjects(
        &self,
    ) -> windows_core::Result<windows_collections::IVectorView<windows_core::IInspectable>> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).AdditionalObjects)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
}
#[repr(C)]
pub struct ICoreWebView2WebMessageReceivedEventArgs2_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub AdditionalObjects: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2WebResourceRequest,
    ICoreWebView2WebResourceRequest_Vtbl,
    0x5c742259_67d2_5df2_8382_0f201b4d7197
);
#[repr(C)]
pub struct ICoreWebView2WebResourceRequest_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2WebResourceRequestedEventArgs,
    ICoreWebView2WebResourceRequestedEventArgs_Vtbl,
    0x577f1fc4_c943_54a9_9700_bd469b48bd41
);
#[repr(C)]
pub struct ICoreWebView2WebResourceRequestedEventArgs_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2WebResourceResponse,
    ICoreWebView2WebResourceResponse_Vtbl,
    0x14621923_e485_5f44_8f5d_bd4243bc398f
);
#[repr(C)]
pub struct ICoreWebView2WebResourceResponse_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2WebResourceResponseReceivedEventArgs,
    ICoreWebView2WebResourceResponseReceivedEventArgs_Vtbl,
    0x12424671_9711_54f4_bcdf_5f307add6ec2
);
#[repr(C)]
pub struct ICoreWebView2WebResourceResponseReceivedEventArgs_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2_10,
    ICoreWebView2_10_Vtbl,
    0xa7b20434_970f_54b1_aa63_3c42671fa9ab
);
impl ICoreWebView2_10 {
    pub(crate) fn BasicAuthenticationRequested<F>(
        &self,
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(
                windows_core::Ref<CoreWebView2>,
                windows_core::Ref<CoreWebView2BasicAuthenticationRequestedEventArgs>,
            ) + Send
            + Sync
            + 'static,
    {
        let handler: TypedEventHandler<
            CoreWebView2,
            CoreWebView2BasicAuthenticationRequestedEventArgs,
        > = {
            let com = windows_core::imp::DelegateBox::<
                TypedEventHandler<CoreWebView2, CoreWebView2BasicAuthenticationRequestedEventArgs>,
                F,
            >::new(
                &TypedEventHandlerBox::<
                    CoreWebView2,
                    CoreWebView2BasicAuthenticationRequestedEventArgs,
                    F,
                >::VTABLE,
                handler,
            );
            unsafe { core::mem::transmute(windows_core::imp::box_new(com)) }
        };
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self).BasicAuthenticationRequested)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemoveBasicAuthenticationRequested,
            ))
        }
    }
}
#[repr(C)]
pub struct ICoreWebView2_10_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub BasicAuthenticationRequested: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveBasicAuthenticationRequested:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2_11,
    ICoreWebView2_11_Vtbl,
    0xc00acbb1_ae32_501f_ad19_9d0ac32d6142
);
impl ICoreWebView2_11 {
    pub(crate) fn ContextMenuRequested<F>(
        &self,
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(
                windows_core::Ref<CoreWebView2>,
                windows_core::Ref<CoreWebView2ContextMenuRequestedEventArgs>,
            ) + Send
            + Sync
            + 'static,
    {
        let handler: TypedEventHandler<CoreWebView2, CoreWebView2ContextMenuRequestedEventArgs> = {
            let com =
                windows_core::imp::DelegateBox::<
                    TypedEventHandler<CoreWebView2, CoreWebView2ContextMenuRequestedEventArgs>,
                    F,
                >::new(
                    &TypedEventHandlerBox::<
                        CoreWebView2,
                        CoreWebView2ContextMenuRequestedEventArgs,
                        F,
                    >::VTABLE,
                    handler,
                );
            unsafe { core::mem::transmute(windows_core::imp::box_new(com)) }
        };
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self).ContextMenuRequested)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemoveContextMenuRequested,
            ))
        }
    }
    pub(crate) fn CallDevToolsProtocolMethodForSessionAsync(
        &self,
        sessionid: &str,
        methodname: &str,
        parametersasjson: &str,
    ) -> windows_core::Result<windows_future::IAsyncOperation<windows_core::HSTRING>> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CallDevToolsProtocolMethodForSessionAsync)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(&windows_core::HSTRING::from(sessionid)),
                core::mem::transmute_copy(&windows_core::HSTRING::from(methodname)),
                core::mem::transmute_copy(&windows_core::HSTRING::from(parametersasjson)),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
}
#[repr(C)]
pub struct ICoreWebView2_11_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub ContextMenuRequested: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveContextMenuRequested:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
    pub CallDevToolsProtocolMethodForSessionAsync:
        unsafe extern "system" fn(
            *mut core::ffi::c_void,
            *mut core::ffi::c_void,
            *mut core::ffi::c_void,
            *mut core::ffi::c_void,
            *mut *mut core::ffi::c_void,
        ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2_12,
    ICoreWebView2_12_Vtbl,
    0xdbbbe9a1_18d3_5f67_b362_0f4ae937d754
);
impl ICoreWebView2_12 {
    pub(crate) fn StatusBarText(&self) -> windows_core::Result<String> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).StatusBarText)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| {
                let hstring: windows_core::HSTRING = core::mem::transmute(result__);
                hstring.to_string_lossy()
            })
        }
    }
    pub(crate) fn StatusBarTextChanged<F>(
        &self,
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(windows_core::Ref<CoreWebView2>, windows_core::Ref<windows_core::IInspectable>)
            + Send
            + Sync
            + 'static,
    {
        let handler: TypedEventHandler<CoreWebView2, windows_core::IInspectable> = {
            let com = windows_core::imp::DelegateBox::<
                TypedEventHandler<CoreWebView2, windows_core::IInspectable>,
                F,
            >::new(
                &TypedEventHandlerBox::<CoreWebView2, windows_core::IInspectable, F>::VTABLE,
                handler,
            );
            unsafe { core::mem::transmute(windows_core::imp::box_new(com)) }
        };
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self).StatusBarTextChanged)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemoveStatusBarTextChanged,
            ))
        }
    }
}
#[repr(C)]
pub struct ICoreWebView2_12_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub StatusBarText: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub StatusBarTextChanged: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveStatusBarTextChanged:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2_13,
    ICoreWebView2_13_Vtbl,
    0x314b5846_dbc7_5de4_a792_647ea0f3296a
);
impl ICoreWebView2_13 {
    pub(crate) fn Profile(&self) -> windows_core::Result<CoreWebView2Profile> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Profile)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
}
#[repr(C)]
pub struct ICoreWebView2_13_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Profile: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2_14,
    ICoreWebView2_14_Vtbl,
    0xa7647b24_3b1e_50a9_be24_6e8ac63fe491
);
impl ICoreWebView2_14 {
    pub(crate) fn ServerCertificateErrorDetected<F>(
        &self,
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(
                windows_core::Ref<CoreWebView2>,
                windows_core::Ref<CoreWebView2ServerCertificateErrorDetectedEventArgs>,
            ) + Send
            + Sync
            + 'static,
    {
        let handler: TypedEventHandler<
            CoreWebView2,
            CoreWebView2ServerCertificateErrorDetectedEventArgs,
        > = {
            let com = windows_core::imp::DelegateBox::<
                TypedEventHandler<
                    CoreWebView2,
                    CoreWebView2ServerCertificateErrorDetectedEventArgs,
                >,
                F,
            >::new(
                &TypedEventHandlerBox::<
                    CoreWebView2,
                    CoreWebView2ServerCertificateErrorDetectedEventArgs,
                    F,
                >::VTABLE,
                handler,
            );
            unsafe { core::mem::transmute(windows_core::imp::box_new(com)) }
        };
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self).ServerCertificateErrorDetected)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemoveServerCertificateErrorDetected,
            ))
        }
    }
    pub(crate) fn ClearServerCertificateErrorActionsAsync(
        &self,
    ) -> windows_core::Result<windows_future::IAsyncAction> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ClearServerCertificateErrorActionsAsync)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
}
#[repr(C)]
pub struct ICoreWebView2_14_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub ServerCertificateErrorDetected: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveServerCertificateErrorDetected:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
    pub ClearServerCertificateErrorActionsAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    )
        -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2_15,
    ICoreWebView2_15_Vtbl,
    0x4443f532_d2ba_5ae2_a9b3_8de62bd5d4a9
);
impl ICoreWebView2_15 {
    pub(crate) fn FaviconUri(&self) -> windows_core::Result<String> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).FaviconUri)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| {
                let hstring: windows_core::HSTRING = core::mem::transmute(result__);
                hstring.to_string_lossy()
            })
        }
    }
    pub(crate) fn FaviconChanged<F>(
        &self,
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(windows_core::Ref<CoreWebView2>, windows_core::Ref<windows_core::IInspectable>)
            + Send
            + Sync
            + 'static,
    {
        let handler: TypedEventHandler<CoreWebView2, windows_core::IInspectable> = {
            let com = windows_core::imp::DelegateBox::<
                TypedEventHandler<CoreWebView2, windows_core::IInspectable>,
                F,
            >::new(
                &TypedEventHandlerBox::<CoreWebView2, windows_core::IInspectable, F>::VTABLE,
                handler,
            );
            unsafe { core::mem::transmute(windows_core::imp::box_new(com)) }
        };
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self).FaviconChanged)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemoveFaviconChanged,
            ))
        }
    }
    pub(crate) fn GetFaviconAsync(
        &self,
        format: CoreWebView2FaviconImageFormat,
    ) -> windows_core::Result<windows_future::IAsyncOperation<IRandomAccessStream>> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).GetFaviconAsync)(
                windows_core::Interface::as_raw(self),
                format,
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
}
#[repr(C)]
pub struct ICoreWebView2_15_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub FaviconUri: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub FaviconChanged: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveFaviconChanged:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
    pub GetFaviconAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        CoreWebView2FaviconImageFormat,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2_16,
    ICoreWebView2_16_Vtbl,
    0x61d0a57c_6c4f_50ff_a137_314b0099a2b8
);
impl ICoreWebView2_16 {
    pub(crate) fn PrintAsync<P0>(
        &self,
        printsettings: P0,
    ) -> windows_core::Result<windows_future::IAsyncOperation<CoreWebView2PrintStatus>>
    where
        P0: windows_core::Param<CoreWebView2PrintSettings>,
    {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).PrintAsync)(
                windows_core::Interface::as_raw(self),
                printsettings.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub(crate) fn ShowPrintUI(
        &self,
        printdialogkind: CoreWebView2PrintDialogKind,
    ) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).ShowPrintUI)(
                windows_core::Interface::as_raw(self),
                printdialogkind,
            )
            .ok()
        }
    }
    pub(crate) fn PrintToPdfStreamAsync<P0>(
        &self,
        printsettings: P0,
    ) -> windows_core::Result<windows_future::IAsyncOperation<IRandomAccessStream>>
    where
        P0: windows_core::Param<CoreWebView2PrintSettings>,
    {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).PrintToPdfStreamAsync)(
                windows_core::Interface::as_raw(self),
                printsettings.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
}
#[repr(C)]
pub struct ICoreWebView2_16_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub PrintAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub ShowPrintUI: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        CoreWebView2PrintDialogKind,
    ) -> windows_core::HRESULT,
    pub PrintToPdfStreamAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2_17,
    ICoreWebView2_17_Vtbl,
    0x2345f9db_5488_559a_82af_9086cc4f7988
);
impl ICoreWebView2_17 {
    pub(crate) fn PostSharedBufferToScript<P0>(
        &self,
        sharedbuffer: P0,
        access: CoreWebView2SharedBufferAccess,
        additionaldataasjson: &str,
    ) -> windows_core::Result<()>
    where
        P0: windows_core::Param<CoreWebView2SharedBuffer>,
    {
        unsafe {
            (windows_core::Interface::vtable(self).PostSharedBufferToScript)(
                windows_core::Interface::as_raw(self),
                sharedbuffer.param().abi(),
                access,
                core::mem::transmute_copy(&windows_core::HSTRING::from(additionaldataasjson)),
            )
            .ok()
        }
    }
}
#[repr(C)]
pub struct ICoreWebView2_17_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub PostSharedBufferToScript: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        CoreWebView2SharedBufferAccess,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2_18,
    ICoreWebView2_18_Vtbl,
    0x94f52e61_9d75_5a81_acd3_830ff29ce6f7
);
impl ICoreWebView2_18 {
    pub(crate) fn LaunchingExternalUriScheme<F>(
        &self,
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(
                windows_core::Ref<CoreWebView2>,
                windows_core::Ref<CoreWebView2LaunchingExternalUriSchemeEventArgs>,
            ) + Send
            + Sync
            + 'static,
    {
        let handler: TypedEventHandler<
            CoreWebView2,
            CoreWebView2LaunchingExternalUriSchemeEventArgs,
        > = {
            let com = windows_core::imp::DelegateBox::<
                TypedEventHandler<CoreWebView2, CoreWebView2LaunchingExternalUriSchemeEventArgs>,
                F,
            >::new(
                &TypedEventHandlerBox::<
                    CoreWebView2,
                    CoreWebView2LaunchingExternalUriSchemeEventArgs,
                    F,
                >::VTABLE,
                handler,
            );
            unsafe { core::mem::transmute(windows_core::imp::box_new(com)) }
        };
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self).LaunchingExternalUriScheme)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemoveLaunchingExternalUriScheme,
            ))
        }
    }
}
#[repr(C)]
pub struct ICoreWebView2_18_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub LaunchingExternalUriScheme: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveLaunchingExternalUriScheme:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2_19,
    ICoreWebView2_19_Vtbl,
    0x35a94a5c_e027_5dc5_8c2b_c2fc7d589159
);
impl ICoreWebView2_19 {
    pub(crate) fn MemoryUsageTargetLevel(
        &self,
    ) -> windows_core::Result<CoreWebView2MemoryUsageTargetLevel> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).MemoryUsageTargetLevel)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub(crate) fn SetMemoryUsageTargetLevel(
        &self,
        value: CoreWebView2MemoryUsageTargetLevel,
    ) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetMemoryUsageTargetLevel)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
}
#[repr(C)]
pub struct ICoreWebView2_19_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub MemoryUsageTargetLevel: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut CoreWebView2MemoryUsageTargetLevel,
    ) -> windows_core::HRESULT,
    pub SetMemoryUsageTargetLevel: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        CoreWebView2MemoryUsageTargetLevel,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2_2,
    ICoreWebView2_2_Vtbl,
    0x578cb133_2873_5408_bd9e_389bbe9fa7fa
);
impl ICoreWebView2_2 {
    pub(crate) fn CookieManager(&self) -> windows_core::Result<CoreWebView2CookieManager> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CookieManager)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub(crate) fn Environment(&self) -> windows_core::Result<CoreWebView2Environment> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Environment)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub(crate) fn WebResourceResponseReceived<F>(
        &self,
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(
                windows_core::Ref<CoreWebView2>,
                windows_core::Ref<CoreWebView2WebResourceResponseReceivedEventArgs>,
            ) + Send
            + Sync
            + 'static,
    {
        let handler: TypedEventHandler<
            CoreWebView2,
            CoreWebView2WebResourceResponseReceivedEventArgs,
        > = {
            let com = windows_core::imp::DelegateBox::<
                TypedEventHandler<CoreWebView2, CoreWebView2WebResourceResponseReceivedEventArgs>,
                F,
            >::new(
                &TypedEventHandlerBox::<
                    CoreWebView2,
                    CoreWebView2WebResourceResponseReceivedEventArgs,
                    F,
                >::VTABLE,
                handler,
            );
            unsafe { core::mem::transmute(windows_core::imp::box_new(com)) }
        };
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self).WebResourceResponseReceived)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemoveWebResourceResponseReceived,
            ))
        }
    }
    pub(crate) fn DOMContentLoaded<F>(
        &self,
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(
                windows_core::Ref<CoreWebView2>,
                windows_core::Ref<CoreWebView2DOMContentLoadedEventArgs>,
            ) + Send
            + Sync
            + 'static,
    {
        let handler: TypedEventHandler<CoreWebView2, CoreWebView2DOMContentLoadedEventArgs> = {
            let com = windows_core::imp::DelegateBox::< TypedEventHandler < CoreWebView2 , CoreWebView2DOMContentLoadedEventArgs > , F >::new (& TypedEventHandlerBox::< CoreWebView2 , CoreWebView2DOMContentLoadedEventArgs , F >::VTABLE , handler) ;
            unsafe { core::mem::transmute(windows_core::imp::box_new(com)) }
        };
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self).DOMContentLoaded)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemoveDOMContentLoaded,
            ))
        }
    }
    pub(crate) fn NavigateWithWebResourceRequest<P0>(&self, request: P0) -> windows_core::Result<()>
    where
        P0: windows_core::Param<CoreWebView2WebResourceRequest>,
    {
        unsafe {
            (windows_core::Interface::vtable(self).NavigateWithWebResourceRequest)(
                windows_core::Interface::as_raw(self),
                request.param().abi(),
            )
            .ok()
        }
    }
}
#[repr(C)]
pub struct ICoreWebView2_2_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub CookieManager: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Environment: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub WebResourceResponseReceived: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveWebResourceResponseReceived:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
    pub DOMContentLoaded: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveDOMContentLoaded:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
    pub NavigateWithWebResourceRequest: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2_20,
    ICoreWebView2_20_Vtbl,
    0x859c4805_e988_50d5_85d7_a50643fc815e
);
impl ICoreWebView2_20 {
    pub(crate) fn FrameId(&self) -> windows_core::Result<u32> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).FrameId)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
}
#[repr(C)]
pub struct ICoreWebView2_20_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub FrameId:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut u32) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2_21,
    ICoreWebView2_21_Vtbl,
    0xf7fc7705_7922_5abc_9e24_c64f1c14b185
);
impl ICoreWebView2_21 {
    pub(crate) fn ExecuteScriptWithResultAsync(
        &self,
        javascript: &str,
    ) -> windows_core::Result<windows_future::IAsyncOperation<CoreWebView2ExecuteScriptResult>>
    {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ExecuteScriptWithResultAsync)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(&windows_core::HSTRING::from(javascript)),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
}
#[repr(C)]
pub struct ICoreWebView2_21_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub ExecuteScriptWithResultAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2_22,
    ICoreWebView2_22_Vtbl,
    0xd58aa4cf_9b67_5419_8565_f401a98feeb2
);
#[repr(C)]
pub struct ICoreWebView2_22_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2_23,
    ICoreWebView2_23_Vtbl,
    0xd6767391_fdfe_5b95_96ae_11de6b8726dd
);
#[repr(C)]
pub struct ICoreWebView2_23_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2_24,
    ICoreWebView2_24_Vtbl,
    0x469056b8_e78d_55ed_9af1_207a7f60911f
);
impl ICoreWebView2_24 {
    pub(crate) fn NotificationReceived<F>(
        &self,
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(
                windows_core::Ref<CoreWebView2>,
                windows_core::Ref<CoreWebView2NotificationReceivedEventArgs>,
            ) + Send
            + Sync
            + 'static,
    {
        let handler: TypedEventHandler<CoreWebView2, CoreWebView2NotificationReceivedEventArgs> = {
            let com =
                windows_core::imp::DelegateBox::<
                    TypedEventHandler<CoreWebView2, CoreWebView2NotificationReceivedEventArgs>,
                    F,
                >::new(
                    &TypedEventHandlerBox::<
                        CoreWebView2,
                        CoreWebView2NotificationReceivedEventArgs,
                        F,
                    >::VTABLE,
                    handler,
                );
            unsafe { core::mem::transmute(windows_core::imp::box_new(com)) }
        };
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self).NotificationReceived)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemoveNotificationReceived,
            ))
        }
    }
}
#[repr(C)]
pub struct ICoreWebView2_24_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub NotificationReceived: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveNotificationReceived:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2_25,
    ICoreWebView2_25_Vtbl,
    0xb8e2edce_d943_5871_8397_483dbd6c0f9e
);
impl ICoreWebView2_25 {
    pub(crate) fn SaveAsUIShowing<F>(
        &self,
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(
                windows_core::Ref<CoreWebView2>,
                windows_core::Ref<CoreWebView2SaveAsUIShowingEventArgs>,
            ) + Send
            + Sync
            + 'static,
    {
        let handler: TypedEventHandler<CoreWebView2, CoreWebView2SaveAsUIShowingEventArgs> = {
            let com = windows_core::imp::DelegateBox::< TypedEventHandler < CoreWebView2 , CoreWebView2SaveAsUIShowingEventArgs > , F >::new (& TypedEventHandlerBox::< CoreWebView2 , CoreWebView2SaveAsUIShowingEventArgs , F >::VTABLE , handler) ;
            unsafe { core::mem::transmute(windows_core::imp::box_new(com)) }
        };
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self).SaveAsUIShowing)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemoveSaveAsUIShowing,
            ))
        }
    }
    pub(crate) fn ShowSaveAsUIAsync(
        &self,
    ) -> windows_core::Result<windows_future::IAsyncOperation<CoreWebView2SaveAsUIResult>> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ShowSaveAsUIAsync)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
}
#[repr(C)]
pub struct ICoreWebView2_25_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub SaveAsUIShowing: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveSaveAsUIShowing:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
    pub ShowSaveAsUIAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2_26,
    ICoreWebView2_26_Vtbl,
    0xe7d803dd_b2f4_5fa3_8e63_114489d4063d
);
impl ICoreWebView2_26 {
    pub(crate) fn SaveFileSecurityCheckStarting<F>(
        &self,
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(
                windows_core::Ref<CoreWebView2>,
                windows_core::Ref<CoreWebView2SaveFileSecurityCheckStartingEventArgs>,
            ) + Send
            + Sync
            + 'static,
    {
        let handler: TypedEventHandler<
            CoreWebView2,
            CoreWebView2SaveFileSecurityCheckStartingEventArgs,
        > = {
            let com = windows_core::imp::DelegateBox::<
                TypedEventHandler<CoreWebView2, CoreWebView2SaveFileSecurityCheckStartingEventArgs>,
                F,
            >::new(
                &TypedEventHandlerBox::<
                    CoreWebView2,
                    CoreWebView2SaveFileSecurityCheckStartingEventArgs,
                    F,
                >::VTABLE,
                handler,
            );
            unsafe { core::mem::transmute(windows_core::imp::box_new(com)) }
        };
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self).SaveFileSecurityCheckStarting)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemoveSaveFileSecurityCheckStarting,
            ))
        }
    }
}
#[repr(C)]
pub struct ICoreWebView2_26_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub SaveFileSecurityCheckStarting: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveSaveFileSecurityCheckStarting:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2_27,
    ICoreWebView2_27_Vtbl,
    0xd964f497_ffdf_5bcd_bf52_ff4585f2ebc2
);
impl ICoreWebView2_27 {
    pub(crate) fn ScreenCaptureStarting<F>(
        &self,
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(
                windows_core::Ref<CoreWebView2>,
                windows_core::Ref<CoreWebView2ScreenCaptureStartingEventArgs>,
            ) + Send
            + Sync
            + 'static,
    {
        let handler: TypedEventHandler<CoreWebView2, CoreWebView2ScreenCaptureStartingEventArgs> = {
            let com =
                windows_core::imp::DelegateBox::<
                    TypedEventHandler<CoreWebView2, CoreWebView2ScreenCaptureStartingEventArgs>,
                    F,
                >::new(
                    &TypedEventHandlerBox::<
                        CoreWebView2,
                        CoreWebView2ScreenCaptureStartingEventArgs,
                        F,
                    >::VTABLE,
                    handler,
                );
            unsafe { core::mem::transmute(windows_core::imp::box_new(com)) }
        };
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self).ScreenCaptureStarting)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemoveScreenCaptureStarting,
            ))
        }
    }
}
#[repr(C)]
pub struct ICoreWebView2_27_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub ScreenCaptureStarting: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveScreenCaptureStarting:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2_28,
    ICoreWebView2_28_Vtbl,
    0x6e43a033_d2e9_59fc_8856_88d4f7438c4d
);
impl ICoreWebView2_28 {
    pub(crate) fn Find(&self) -> windows_core::Result<CoreWebView2Find> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Find)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
}
#[repr(C)]
pub struct ICoreWebView2_28_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Find: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2_29,
    ICoreWebView2_29_Vtbl,
    0xf12726d8_60e0_5399_9d46_8dede2b4f40a
);
impl ICoreWebView2_29 {
    pub(crate) fn DedicatedWorkerCreated<F>(
        &self,
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(
                windows_core::Ref<CoreWebView2>,
                windows_core::Ref<CoreWebView2DedicatedWorkerCreatedEventArgs>,
            ) + Send
            + Sync
            + 'static,
    {
        let handler: TypedEventHandler<CoreWebView2, CoreWebView2DedicatedWorkerCreatedEventArgs> = {
            let com =
                windows_core::imp::DelegateBox::<
                    TypedEventHandler<CoreWebView2, CoreWebView2DedicatedWorkerCreatedEventArgs>,
                    F,
                >::new(
                    &TypedEventHandlerBox::<
                        CoreWebView2,
                        CoreWebView2DedicatedWorkerCreatedEventArgs,
                        F,
                    >::VTABLE,
                    handler,
                );
            unsafe { core::mem::transmute(windows_core::imp::box_new(com)) }
        };
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self).DedicatedWorkerCreated)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemoveDedicatedWorkerCreated,
            ))
        }
    }
}
#[repr(C)]
pub struct ICoreWebView2_29_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub DedicatedWorkerCreated: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveDedicatedWorkerCreated:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2_3,
    ICoreWebView2_3_Vtbl,
    0xa8c76ae7_6170_5dfe_8f00_79cd76a9b4d9
);
impl ICoreWebView2_3 {
    pub(crate) fn IsSuspended(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).IsSuspended)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub(crate) fn TrySuspendAsync(
        &self,
    ) -> windows_core::Result<windows_future::IAsyncOperation<bool>> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).TrySuspendAsync)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub(crate) fn Resume(&self) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).Resume)(windows_core::Interface::as_raw(self))
                .ok()
        }
    }
    pub(crate) fn SetVirtualHostNameToFolderMapping(
        &self,
        hostname: &str,
        folderpath: &str,
        accesskind: CoreWebView2HostResourceAccessKind,
    ) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetVirtualHostNameToFolderMapping)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(&windows_core::HSTRING::from(hostname)),
                core::mem::transmute_copy(&windows_core::HSTRING::from(folderpath)),
                accesskind,
            )
            .ok()
        }
    }
    pub(crate) fn ClearVirtualHostNameToFolderMapping(
        &self,
        hostname: &str,
    ) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).ClearVirtualHostNameToFolderMapping)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(&windows_core::HSTRING::from(hostname)),
            )
            .ok()
        }
    }
}
#[repr(C)]
pub struct ICoreWebView2_3_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub IsSuspended:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub TrySuspendAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Resume: unsafe extern "system" fn(*mut core::ffi::c_void) -> windows_core::HRESULT,
    pub SetVirtualHostNameToFolderMapping: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        CoreWebView2HostResourceAccessKind,
    ) -> windows_core::HRESULT,
    pub ClearVirtualHostNameToFolderMapping: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    )
        -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2_4,
    ICoreWebView2_4_Vtbl,
    0x4ac595ce_1502_5775_b2c8_22c11a369c25
);
impl ICoreWebView2_4 {
    pub(crate) fn FrameCreated<F>(
        &self,
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(
                windows_core::Ref<CoreWebView2>,
                windows_core::Ref<CoreWebView2FrameCreatedEventArgs>,
            ) + Send
            + Sync
            + 'static,
    {
        let handler: TypedEventHandler<CoreWebView2, CoreWebView2FrameCreatedEventArgs> = {
            let com = windows_core::imp::DelegateBox::<
                TypedEventHandler<CoreWebView2, CoreWebView2FrameCreatedEventArgs>,
                F,
            >::new(
                &TypedEventHandlerBox::<CoreWebView2, CoreWebView2FrameCreatedEventArgs, F>::VTABLE,
                handler,
            );
            unsafe { core::mem::transmute(windows_core::imp::box_new(com)) }
        };
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self).FrameCreated)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemoveFrameCreated,
            ))
        }
    }
    pub(crate) fn DownloadStarting<F>(
        &self,
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(
                windows_core::Ref<CoreWebView2>,
                windows_core::Ref<CoreWebView2DownloadStartingEventArgs>,
            ) + Send
            + Sync
            + 'static,
    {
        let handler: TypedEventHandler<CoreWebView2, CoreWebView2DownloadStartingEventArgs> = {
            let com = windows_core::imp::DelegateBox::< TypedEventHandler < CoreWebView2 , CoreWebView2DownloadStartingEventArgs > , F >::new (& TypedEventHandlerBox::< CoreWebView2 , CoreWebView2DownloadStartingEventArgs , F >::VTABLE , handler) ;
            unsafe { core::mem::transmute(windows_core::imp::box_new(com)) }
        };
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self).DownloadStarting)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemoveDownloadStarting,
            ))
        }
    }
}
#[repr(C)]
pub struct ICoreWebView2_4_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub FrameCreated: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveFrameCreated:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
    pub DownloadStarting: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveDownloadStarting:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2_5,
    ICoreWebView2_5_Vtbl,
    0xdd6af643_220c_5dc6_b0a8_22c41e472595
);
impl ICoreWebView2_5 {
    pub(crate) fn ClientCertificateRequested<F>(
        &self,
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(
                windows_core::Ref<CoreWebView2>,
                windows_core::Ref<CoreWebView2ClientCertificateRequestedEventArgs>,
            ) + Send
            + Sync
            + 'static,
    {
        let handler: TypedEventHandler<
            CoreWebView2,
            CoreWebView2ClientCertificateRequestedEventArgs,
        > = {
            let com = windows_core::imp::DelegateBox::<
                TypedEventHandler<CoreWebView2, CoreWebView2ClientCertificateRequestedEventArgs>,
                F,
            >::new(
                &TypedEventHandlerBox::<
                    CoreWebView2,
                    CoreWebView2ClientCertificateRequestedEventArgs,
                    F,
                >::VTABLE,
                handler,
            );
            unsafe { core::mem::transmute(windows_core::imp::box_new(com)) }
        };
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self).ClientCertificateRequested)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemoveClientCertificateRequested,
            ))
        }
    }
}
#[repr(C)]
pub struct ICoreWebView2_5_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub ClientCertificateRequested: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveClientCertificateRequested:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2_6,
    ICoreWebView2_6_Vtbl,
    0x92b34b96_853d_5bb6_ac52_30297ce805f1
);
impl ICoreWebView2_6 {
    pub(crate) fn OpenTaskManagerWindow(&self) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).OpenTaskManagerWindow)(
                windows_core::Interface::as_raw(self),
            )
            .ok()
        }
    }
}
#[repr(C)]
pub struct ICoreWebView2_6_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub OpenTaskManagerWindow:
        unsafe extern "system" fn(*mut core::ffi::c_void) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2_7,
    ICoreWebView2_7_Vtbl,
    0xf9b7107a_2e09_5596_a033_911ba12315f7
);
impl ICoreWebView2_7 {
    pub(crate) fn PrintToPdfAsync<P1>(
        &self,
        resultfilepath: &str,
        printsettings: P1,
    ) -> windows_core::Result<windows_future::IAsyncOperation<bool>>
    where
        P1: windows_core::Param<CoreWebView2PrintSettings>,
    {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).PrintToPdfAsync)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(&windows_core::HSTRING::from(resultfilepath)),
                printsettings.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
}
#[repr(C)]
pub struct ICoreWebView2_7_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub PrintToPdfAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2_8,
    ICoreWebView2_8_Vtbl,
    0xaa2503c0_8d1c_5a3d_b898_f55f7595268a
);
impl ICoreWebView2_8 {
    pub(crate) fn IsMuted(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).IsMuted)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub(crate) fn SetIsMuted(&self, value: bool) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetIsMuted)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub(crate) fn IsDocumentPlayingAudio(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).IsDocumentPlayingAudio)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub(crate) fn IsMutedChanged<F>(
        &self,
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(windows_core::Ref<CoreWebView2>, windows_core::Ref<windows_core::IInspectable>)
            + Send
            + Sync
            + 'static,
    {
        let handler: TypedEventHandler<CoreWebView2, windows_core::IInspectable> = {
            let com = windows_core::imp::DelegateBox::<
                TypedEventHandler<CoreWebView2, windows_core::IInspectable>,
                F,
            >::new(
                &TypedEventHandlerBox::<CoreWebView2, windows_core::IInspectable, F>::VTABLE,
                handler,
            );
            unsafe { core::mem::transmute(windows_core::imp::box_new(com)) }
        };
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self).IsMutedChanged)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemoveIsMutedChanged,
            ))
        }
    }
    pub(crate) fn IsDocumentPlayingAudioChanged<F>(
        &self,
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(windows_core::Ref<CoreWebView2>, windows_core::Ref<windows_core::IInspectable>)
            + Send
            + Sync
            + 'static,
    {
        let handler: TypedEventHandler<CoreWebView2, windows_core::IInspectable> = {
            let com = windows_core::imp::DelegateBox::<
                TypedEventHandler<CoreWebView2, windows_core::IInspectable>,
                F,
            >::new(
                &TypedEventHandlerBox::<CoreWebView2, windows_core::IInspectable, F>::VTABLE,
                handler,
            );
            unsafe { core::mem::transmute(windows_core::imp::box_new(com)) }
        };
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self).IsDocumentPlayingAudioChanged)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemoveIsDocumentPlayingAudioChanged,
            ))
        }
    }
}
#[repr(C)]
pub struct ICoreWebView2_8_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub IsMuted:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetIsMuted:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
    pub IsDocumentPlayingAudio:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub IsMutedChanged: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveIsMutedChanged:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
    pub IsDocumentPlayingAudioChanged: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveIsDocumentPlayingAudioChanged:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2_9,
    ICoreWebView2_9_Vtbl,
    0x64b2ec16_0b29_5216_bf86_e575c88f7031
);
impl ICoreWebView2_9 {
    pub(crate) fn IsDefaultDownloadDialogOpen(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).IsDefaultDownloadDialogOpen)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub(crate) fn DefaultDownloadDialogCornerAlignment(
        &self,
    ) -> windows_core::Result<CoreWebView2DefaultDownloadDialogCornerAlignment> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).DefaultDownloadDialogCornerAlignment)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub(crate) fn SetDefaultDownloadDialogCornerAlignment(
        &self,
        value: CoreWebView2DefaultDownloadDialogCornerAlignment,
    ) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetDefaultDownloadDialogCornerAlignment)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub(crate) fn DefaultDownloadDialogMargin(&self) -> windows_core::Result<Point> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).DefaultDownloadDialogMargin)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub(crate) fn SetDefaultDownloadDialogMargin(&self, value: Point) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetDefaultDownloadDialogMargin)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub(crate) fn IsDefaultDownloadDialogOpenChanged<F>(
        &self,
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(windows_core::Ref<CoreWebView2>, windows_core::Ref<windows_core::IInspectable>)
            + Send
            + Sync
            + 'static,
    {
        let handler: TypedEventHandler<CoreWebView2, windows_core::IInspectable> = {
            let com = windows_core::imp::DelegateBox::<
                TypedEventHandler<CoreWebView2, windows_core::IInspectable>,
                F,
            >::new(
                &TypedEventHandlerBox::<CoreWebView2, windows_core::IInspectable, F>::VTABLE,
                handler,
            );
            unsafe { core::mem::transmute(windows_core::imp::box_new(com)) }
        };
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self)
                .IsDefaultDownloadDialogOpenChanged)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemoveIsDefaultDownloadDialogOpenChanged,
            ))
        }
    }
    pub(crate) fn OpenDefaultDownloadDialog(&self) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).OpenDefaultDownloadDialog)(
                windows_core::Interface::as_raw(self),
            )
            .ok()
        }
    }
    pub(crate) fn CloseDefaultDownloadDialog(&self) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).CloseDefaultDownloadDialog)(
                windows_core::Interface::as_raw(self),
            )
            .ok()
        }
    }
}
#[repr(C)]
pub struct ICoreWebView2_9_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub IsDefaultDownloadDialogOpen:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub DefaultDownloadDialogCornerAlignment: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut CoreWebView2DefaultDownloadDialogCornerAlignment,
    )
        -> windows_core::HRESULT,
    pub SetDefaultDownloadDialogCornerAlignment: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        CoreWebView2DefaultDownloadDialogCornerAlignment,
    )
        -> windows_core::HRESULT,
    pub DefaultDownloadDialogMargin:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut Point) -> windows_core::HRESULT,
    pub SetDefaultDownloadDialogMargin:
        unsafe extern "system" fn(*mut core::ffi::c_void, Point) -> windows_core::HRESULT,
    pub IsDefaultDownloadDialogOpenChanged: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveIsDefaultDownloadDialogOpenChanged:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
    pub OpenDefaultDownloadDialog:
        unsafe extern "system" fn(*mut core::ffi::c_void) -> windows_core::HRESULT,
    pub CloseDefaultDownloadDialog:
        unsafe extern "system" fn(*mut core::ffi::c_void) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2_Manual,
    ICoreWebView2_Manual_Vtbl,
    0x2d988546_9962_516b_be53_859fb0f50179
);
impl ICoreWebView2_Manual {
    pub(crate) fn AddWebResourceRequestedFilter(
        &self,
        uri: &str,
        resourcecontext: CoreWebView2WebResourceContext,
        requestsourcekinds: CoreWebView2WebResourceRequestSourceKinds,
    ) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).AddWebResourceRequestedFilter)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(&windows_core::HSTRING::from(uri)),
                resourcecontext,
                requestsourcekinds,
            )
            .ok()
        }
    }
    pub(crate) fn RemoveWebResourceRequestedFilter(
        &self,
        uri: &str,
        resourcecontext: CoreWebView2WebResourceContext,
        requestsourcekinds: CoreWebView2WebResourceRequestSourceKinds,
    ) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).RemoveWebResourceRequestedFilter)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(&windows_core::HSTRING::from(uri)),
                resourcecontext,
                requestsourcekinds,
            )
            .ok()
        }
    }
}
#[repr(C)]
pub struct ICoreWebView2_Manual_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub AddWebResourceRequestedFilter: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        CoreWebView2WebResourceContext,
        CoreWebView2WebResourceRequestSourceKinds,
    ) -> windows_core::HRESULT,
    pub RemoveWebResourceRequestedFilter: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        CoreWebView2WebResourceContext,
        CoreWebView2WebResourceRequestSourceKinds,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2_Manual2,
    ICoreWebView2_Manual2_Vtbl,
    0x57d0c484_f304_52d4_85a6_68cfafd63b61
);
impl ICoreWebView2_Manual2 {
    pub(crate) fn PostWebMessageAsJson<P1>(
        &self,
        webmessageasjson: &str,
        additionalobjects: P1,
    ) -> windows_core::Result<()>
    where
        P1: windows_core::Param<windows_collections::IVectorView<windows_core::IInspectable>>,
    {
        unsafe {
            (windows_core::Interface::vtable(self).PostWebMessageAsJson)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(&windows_core::HSTRING::from(webmessageasjson)),
                additionalobjects.param().abi(),
            )
            .ok()
        }
    }
}
#[repr(C)]
pub struct ICoreWebView2_Manual2_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub PostWebMessageAsJson: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWindow,
    ICoreWindow_Vtbl,
    0x79b9d5f2_879e_4b89_b798_79e47598030c
);
windows_core::imp::interface_hierarchy!(
    ICoreWindow,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl ICoreWindow {
    pub(crate) fn AutomationHostProvider(
        &self,
    ) -> windows_core::Result<windows_core::IInspectable> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).AutomationHostProvider)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub(crate) fn Bounds(&self) -> windows_core::Result<Rect> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Bounds)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub(crate) fn CustomProperties(&self) -> windows_core::Result<IPropertySet> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CustomProperties)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub(crate) fn Dispatcher(&self) -> windows_core::Result<CoreDispatcher> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Dispatcher)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub(crate) fn FlowDirection(&self) -> windows_core::Result<CoreWindowFlowDirection> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).FlowDirection)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub(crate) fn SetFlowDirection(
        &self,
        value: CoreWindowFlowDirection,
    ) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetFlowDirection)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub(crate) fn IsInputEnabled(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).IsInputEnabled)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub(crate) fn SetIsInputEnabled(&self, value: bool) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetIsInputEnabled)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub(crate) fn PointerCursor(&self) -> windows_core::Result<CoreCursor> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).PointerCursor)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub(crate) fn SetPointerCursor<P0>(&self, value: P0) -> windows_core::Result<()>
    where
        P0: windows_core::Param<CoreCursor>,
    {
        unsafe {
            (windows_core::Interface::vtable(self).SetPointerCursor)(
                windows_core::Interface::as_raw(self),
                value.param().abi(),
            )
            .ok()
        }
    }
    pub(crate) fn PointerPosition(&self) -> windows_core::Result<Point> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).PointerPosition)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub(crate) fn Visible(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Visible)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub(crate) fn Activate(&self) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).Activate)(windows_core::Interface::as_raw(self))
                .ok()
        }
    }
    pub(crate) fn Close(&self) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).Close)(windows_core::Interface::as_raw(self))
                .ok()
        }
    }
    pub(crate) fn GetAsyncKeyState(
        &self,
        virtualkey: VirtualKey,
    ) -> windows_core::Result<CoreVirtualKeyStates> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).GetAsyncKeyState)(
                windows_core::Interface::as_raw(self),
                virtualkey,
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub(crate) fn GetKeyState(
        &self,
        virtualkey: VirtualKey,
    ) -> windows_core::Result<CoreVirtualKeyStates> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).GetKeyState)(
                windows_core::Interface::as_raw(self),
                virtualkey,
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub(crate) fn ReleasePointerCapture(&self) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).ReleasePointerCapture)(
                windows_core::Interface::as_raw(self),
            )
            .ok()
        }
    }
    pub(crate) fn SetPointerCapture(&self) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetPointerCapture)(
                windows_core::Interface::as_raw(self),
            )
            .ok()
        }
    }
    pub(crate) fn Activated<F>(
        &self,
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(windows_core::Ref<CoreWindow>, windows_core::Ref<WindowActivatedEventArgs>)
            + Send
            + Sync
            + 'static,
    {
        let handler: TypedEventHandler<CoreWindow, WindowActivatedEventArgs> = {
            let com = windows_core::imp::DelegateBox::<
                TypedEventHandler<CoreWindow, WindowActivatedEventArgs>,
                F,
            >::new(
                &TypedEventHandlerBox::<CoreWindow, WindowActivatedEventArgs, F>::VTABLE,
                handler,
            );
            unsafe { core::mem::transmute(windows_core::imp::box_new(com)) }
        };
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self).Activated)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemoveActivated,
            ))
        }
    }
    pub(crate) fn AutomationProviderRequested<F>(
        &self,
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(
                windows_core::Ref<CoreWindow>,
                windows_core::Ref<AutomationProviderRequestedEventArgs>,
            ) + Send
            + Sync
            + 'static,
    {
        let handler: TypedEventHandler<CoreWindow, AutomationProviderRequestedEventArgs> = {
            let com = windows_core::imp::DelegateBox::< TypedEventHandler < CoreWindow , AutomationProviderRequestedEventArgs > , F >::new (& TypedEventHandlerBox::< CoreWindow , AutomationProviderRequestedEventArgs , F >::VTABLE , handler) ;
            unsafe { core::mem::transmute(windows_core::imp::box_new(com)) }
        };
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self).AutomationProviderRequested)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemoveAutomationProviderRequested,
            ))
        }
    }
    pub(crate) fn CharacterReceived<F>(
        &self,
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(windows_core::Ref<CoreWindow>, windows_core::Ref<CharacterReceivedEventArgs>)
            + Send
            + Sync
            + 'static,
    {
        let handler: TypedEventHandler<CoreWindow, CharacterReceivedEventArgs> = {
            let com = windows_core::imp::DelegateBox::<
                TypedEventHandler<CoreWindow, CharacterReceivedEventArgs>,
                F,
            >::new(
                &TypedEventHandlerBox::<CoreWindow, CharacterReceivedEventArgs, F>::VTABLE,
                handler,
            );
            unsafe { core::mem::transmute(windows_core::imp::box_new(com)) }
        };
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self).CharacterReceived)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemoveCharacterReceived,
            ))
        }
    }
    pub(crate) fn Closed<F>(&self, handler: F) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(windows_core::Ref<CoreWindow>, windows_core::Ref<CoreWindowEventArgs>)
            + Send
            + Sync
            + 'static,
    {
        let handler: TypedEventHandler<CoreWindow, CoreWindowEventArgs> = {
            let com = windows_core::imp::DelegateBox::<
                TypedEventHandler<CoreWindow, CoreWindowEventArgs>,
                F,
            >::new(
                &TypedEventHandlerBox::<CoreWindow, CoreWindowEventArgs, F>::VTABLE,
                handler,
            );
            unsafe { core::mem::transmute(windows_core::imp::box_new(com)) }
        };
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self).Closed)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemoveClosed,
            ))
        }
    }
    pub(crate) fn InputEnabled<F>(
        &self,
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(windows_core::Ref<CoreWindow>, windows_core::Ref<InputEnabledEventArgs>)
            + Send
            + Sync
            + 'static,
    {
        let handler: TypedEventHandler<CoreWindow, InputEnabledEventArgs> = {
            let com = windows_core::imp::DelegateBox::<
                TypedEventHandler<CoreWindow, InputEnabledEventArgs>,
                F,
            >::new(
                &TypedEventHandlerBox::<CoreWindow, InputEnabledEventArgs, F>::VTABLE,
                handler,
            );
            unsafe { core::mem::transmute(windows_core::imp::box_new(com)) }
        };
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self).InputEnabled)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemoveInputEnabled,
            ))
        }
    }
    pub(crate) fn KeyDown<F>(&self, handler: F) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(windows_core::Ref<CoreWindow>, windows_core::Ref<KeyEventArgs>)
            + Send
            + Sync
            + 'static,
    {
        let handler: TypedEventHandler<CoreWindow, KeyEventArgs> = {
            let com = windows_core::imp::DelegateBox::<
                TypedEventHandler<CoreWindow, KeyEventArgs>,
                F,
            >::new(
                &TypedEventHandlerBox::<CoreWindow, KeyEventArgs, F>::VTABLE,
                handler,
            );
            unsafe { core::mem::transmute(windows_core::imp::box_new(com)) }
        };
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self).KeyDown)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemoveKeyDown,
            ))
        }
    }
    pub(crate) fn KeyUp<F>(&self, handler: F) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(windows_core::Ref<CoreWindow>, windows_core::Ref<KeyEventArgs>)
            + Send
            + Sync
            + 'static,
    {
        let handler: TypedEventHandler<CoreWindow, KeyEventArgs> = {
            let com = windows_core::imp::DelegateBox::<
                TypedEventHandler<CoreWindow, KeyEventArgs>,
                F,
            >::new(
                &TypedEventHandlerBox::<CoreWindow, KeyEventArgs, F>::VTABLE,
                handler,
            );
            unsafe { core::mem::transmute(windows_core::imp::box_new(com)) }
        };
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self).KeyUp)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemoveKeyUp,
            ))
        }
    }
    pub(crate) fn PointerCaptureLost<F>(
        &self,
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(windows_core::Ref<CoreWindow>, windows_core::Ref<PointerEventArgs>)
            + Send
            + Sync
            + 'static,
    {
        let handler: TypedEventHandler<CoreWindow, PointerEventArgs> = {
            let com = windows_core::imp::DelegateBox::<
                TypedEventHandler<CoreWindow, PointerEventArgs>,
                F,
            >::new(
                &TypedEventHandlerBox::<CoreWindow, PointerEventArgs, F>::VTABLE,
                handler,
            );
            unsafe { core::mem::transmute(windows_core::imp::box_new(com)) }
        };
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self).PointerCaptureLost)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemovePointerCaptureLost,
            ))
        }
    }
    pub(crate) fn PointerEntered<F>(
        &self,
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(windows_core::Ref<CoreWindow>, windows_core::Ref<PointerEventArgs>)
            + Send
            + Sync
            + 'static,
    {
        let handler: TypedEventHandler<CoreWindow, PointerEventArgs> = {
            let com = windows_core::imp::DelegateBox::<
                TypedEventHandler<CoreWindow, PointerEventArgs>,
                F,
            >::new(
                &TypedEventHandlerBox::<CoreWindow, PointerEventArgs, F>::VTABLE,
                handler,
            );
            unsafe { core::mem::transmute(windows_core::imp::box_new(com)) }
        };
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self).PointerEntered)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemovePointerEntered,
            ))
        }
    }
    pub(crate) fn PointerExited<F>(
        &self,
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(windows_core::Ref<CoreWindow>, windows_core::Ref<PointerEventArgs>)
            + Send
            + Sync
            + 'static,
    {
        let handler: TypedEventHandler<CoreWindow, PointerEventArgs> = {
            let com = windows_core::imp::DelegateBox::<
                TypedEventHandler<CoreWindow, PointerEventArgs>,
                F,
            >::new(
                &TypedEventHandlerBox::<CoreWindow, PointerEventArgs, F>::VTABLE,
                handler,
            );
            unsafe { core::mem::transmute(windows_core::imp::box_new(com)) }
        };
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self).PointerExited)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemovePointerExited,
            ))
        }
    }
    pub(crate) fn PointerMoved<F>(
        &self,
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(windows_core::Ref<CoreWindow>, windows_core::Ref<PointerEventArgs>)
            + Send
            + Sync
            + 'static,
    {
        let handler: TypedEventHandler<CoreWindow, PointerEventArgs> = {
            let com = windows_core::imp::DelegateBox::<
                TypedEventHandler<CoreWindow, PointerEventArgs>,
                F,
            >::new(
                &TypedEventHandlerBox::<CoreWindow, PointerEventArgs, F>::VTABLE,
                handler,
            );
            unsafe { core::mem::transmute(windows_core::imp::box_new(com)) }
        };
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self).PointerMoved)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemovePointerMoved,
            ))
        }
    }
    pub(crate) fn PointerPressed<F>(
        &self,
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(windows_core::Ref<CoreWindow>, windows_core::Ref<PointerEventArgs>)
            + Send
            + Sync
            + 'static,
    {
        let handler: TypedEventHandler<CoreWindow, PointerEventArgs> = {
            let com = windows_core::imp::DelegateBox::<
                TypedEventHandler<CoreWindow, PointerEventArgs>,
                F,
            >::new(
                &TypedEventHandlerBox::<CoreWindow, PointerEventArgs, F>::VTABLE,
                handler,
            );
            unsafe { core::mem::transmute(windows_core::imp::box_new(com)) }
        };
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self).PointerPressed)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemovePointerPressed,
            ))
        }
    }
    pub(crate) fn PointerReleased<F>(
        &self,
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(windows_core::Ref<CoreWindow>, windows_core::Ref<PointerEventArgs>)
            + Send
            + Sync
            + 'static,
    {
        let handler: TypedEventHandler<CoreWindow, PointerEventArgs> = {
            let com = windows_core::imp::DelegateBox::<
                TypedEventHandler<CoreWindow, PointerEventArgs>,
                F,
            >::new(
                &TypedEventHandlerBox::<CoreWindow, PointerEventArgs, F>::VTABLE,
                handler,
            );
            unsafe { core::mem::transmute(windows_core::imp::box_new(com)) }
        };
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self).PointerReleased)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemovePointerReleased,
            ))
        }
    }
    pub(crate) fn TouchHitTesting<F>(
        &self,
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(windows_core::Ref<CoreWindow>, windows_core::Ref<TouchHitTestingEventArgs>)
            + Send
            + Sync
            + 'static,
    {
        let handler: TypedEventHandler<CoreWindow, TouchHitTestingEventArgs> = {
            let com = windows_core::imp::DelegateBox::<
                TypedEventHandler<CoreWindow, TouchHitTestingEventArgs>,
                F,
            >::new(
                &TypedEventHandlerBox::<CoreWindow, TouchHitTestingEventArgs, F>::VTABLE,
                handler,
            );
            unsafe { core::mem::transmute(windows_core::imp::box_new(com)) }
        };
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self).TouchHitTesting)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemoveTouchHitTesting,
            ))
        }
    }
    pub(crate) fn PointerWheelChanged<F>(
        &self,
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(windows_core::Ref<CoreWindow>, windows_core::Ref<PointerEventArgs>)
            + Send
            + Sync
            + 'static,
    {
        let handler: TypedEventHandler<CoreWindow, PointerEventArgs> = {
            let com = windows_core::imp::DelegateBox::<
                TypedEventHandler<CoreWindow, PointerEventArgs>,
                F,
            >::new(
                &TypedEventHandlerBox::<CoreWindow, PointerEventArgs, F>::VTABLE,
                handler,
            );
            unsafe { core::mem::transmute(windows_core::imp::box_new(com)) }
        };
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self).PointerWheelChanged)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemovePointerWheelChanged,
            ))
        }
    }
    pub(crate) fn SizeChanged<F>(
        &self,
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(windows_core::Ref<CoreWindow>, windows_core::Ref<WindowSizeChangedEventArgs>)
            + Send
            + Sync
            + 'static,
    {
        let handler: TypedEventHandler<CoreWindow, WindowSizeChangedEventArgs> = {
            let com = windows_core::imp::DelegateBox::<
                TypedEventHandler<CoreWindow, WindowSizeChangedEventArgs>,
                F,
            >::new(
                &TypedEventHandlerBox::<CoreWindow, WindowSizeChangedEventArgs, F>::VTABLE,
                handler,
            );
            unsafe { core::mem::transmute(windows_core::imp::box_new(com)) }
        };
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self).SizeChanged)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemoveSizeChanged,
            ))
        }
    }
    pub(crate) fn VisibilityChanged<F>(
        &self,
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(windows_core::Ref<CoreWindow>, windows_core::Ref<VisibilityChangedEventArgs>)
            + Send
            + Sync
            + 'static,
    {
        let handler: TypedEventHandler<CoreWindow, VisibilityChangedEventArgs> = {
            let com = windows_core::imp::DelegateBox::<
                TypedEventHandler<CoreWindow, VisibilityChangedEventArgs>,
                F,
            >::new(
                &TypedEventHandlerBox::<CoreWindow, VisibilityChangedEventArgs, F>::VTABLE,
                handler,
            );
            unsafe { core::mem::transmute(windows_core::imp::box_new(com)) }
        };
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self).VisibilityChanged)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemoveVisibilityChanged,
            ))
        }
    }
}
#[repr(C)]
pub struct ICoreWindow_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub AutomationHostProvider: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Bounds:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut Rect) -> windows_core::HRESULT,
    pub CustomProperties: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Dispatcher: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub FlowDirection: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut CoreWindowFlowDirection,
    ) -> windows_core::HRESULT,
    pub SetFlowDirection: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        CoreWindowFlowDirection,
    ) -> windows_core::HRESULT,
    pub IsInputEnabled:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetIsInputEnabled:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
    pub PointerCursor: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub SetPointerCursor: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub PointerPosition:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut Point) -> windows_core::HRESULT,
    pub Visible:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub Activate: unsafe extern "system" fn(*mut core::ffi::c_void) -> windows_core::HRESULT,
    pub Close: unsafe extern "system" fn(*mut core::ffi::c_void) -> windows_core::HRESULT,
    pub GetAsyncKeyState: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        VirtualKey,
        *mut CoreVirtualKeyStates,
    ) -> windows_core::HRESULT,
    pub GetKeyState: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        VirtualKey,
        *mut CoreVirtualKeyStates,
    ) -> windows_core::HRESULT,
    pub ReleasePointerCapture:
        unsafe extern "system" fn(*mut core::ffi::c_void) -> windows_core::HRESULT,
    pub SetPointerCapture:
        unsafe extern "system" fn(*mut core::ffi::c_void) -> windows_core::HRESULT,
    pub Activated: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveActivated:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
    pub AutomationProviderRequested: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveAutomationProviderRequested:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
    pub CharacterReceived: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveCharacterReceived:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
    pub Closed: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveClosed:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
    pub InputEnabled: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveInputEnabled:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
    pub KeyDown: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveKeyDown:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
    pub KeyUp: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveKeyUp:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
    pub PointerCaptureLost: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemovePointerCaptureLost:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
    pub PointerEntered: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemovePointerEntered:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
    pub PointerExited: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemovePointerExited:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
    pub PointerMoved: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemovePointerMoved:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
    pub PointerPressed: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemovePointerPressed:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
    pub PointerReleased: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemovePointerReleased:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
    pub TouchHitTesting: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveTouchHitTesting:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
    pub PointerWheelChanged: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemovePointerWheelChanged:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
    pub SizeChanged: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveSizeChanged:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
    pub VisibilityChanged: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveVisibilityChanged:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWindow2,
    ICoreWindow2_Vtbl,
    0x7c2b1b85_6917_4361_9c02_0d9e3a420b95
);
impl ICoreWindow2 {
    pub(crate) fn SetPointerPosition(&self, value: Point) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetPointerPosition)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
}
#[repr(C)]
pub struct ICoreWindow2_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub SetPointerPosition:
        unsafe extern "system" fn(*mut core::ffi::c_void, Point) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWindow3,
    ICoreWindow3_Vtbl,
    0x32c20dd8_faef_4375_a2ab_32640e4815c7
);
impl ICoreWindow3 {
    pub(crate) fn ClosestInteractiveBoundsRequested<F>(
        &self,
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(
                windows_core::Ref<CoreWindow>,
                windows_core::Ref<ClosestInteractiveBoundsRequestedEventArgs>,
            ) + Send
            + Sync
            + 'static,
    {
        let handler: TypedEventHandler<CoreWindow, ClosestInteractiveBoundsRequestedEventArgs> = {
            let com =
                windows_core::imp::DelegateBox::<
                    TypedEventHandler<CoreWindow, ClosestInteractiveBoundsRequestedEventArgs>,
                    F,
                >::new(
                    &TypedEventHandlerBox::<
                        CoreWindow,
                        ClosestInteractiveBoundsRequestedEventArgs,
                        F,
                    >::VTABLE,
                    handler,
                );
            unsafe { core::mem::transmute(windows_core::imp::box_new(com)) }
        };
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ =
                (windows_core::Interface::vtable(self).ClosestInteractiveBoundsRequested)(
                    windows_core::Interface::as_raw(self),
                    windows_core::Interface::as_raw(&handler),
                    &mut result__,
                )
                .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemoveClosestInteractiveBoundsRequested,
            ))
        }
    }
    pub(crate) fn GetCurrentKeyEventDeviceId(&self) -> windows_core::Result<String> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).GetCurrentKeyEventDeviceId)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| {
                let hstring: windows_core::HSTRING = core::mem::transmute(result__);
                hstring.to_string_lossy()
            })
        }
    }
}
#[repr(C)]
pub struct ICoreWindow3_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub ClosestInteractiveBoundsRequested: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveClosestInteractiveBoundsRequested:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
    pub GetCurrentKeyEventDeviceId: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWindow4,
    ICoreWindow4_Vtbl,
    0x35caf0d0_47f0_436c_af97_0dd88f6f5f02
);
impl ICoreWindow4 {
    pub(crate) fn ResizeStarted<F>(
        &self,
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(windows_core::Ref<CoreWindow>, windows_core::Ref<windows_core::IInspectable>)
            + Send
            + Sync
            + 'static,
    {
        let handler: TypedEventHandler<CoreWindow, windows_core::IInspectable> = {
            let com = windows_core::imp::DelegateBox::<
                TypedEventHandler<CoreWindow, windows_core::IInspectable>,
                F,
            >::new(
                &TypedEventHandlerBox::<CoreWindow, windows_core::IInspectable, F>::VTABLE,
                handler,
            );
            unsafe { core::mem::transmute(windows_core::imp::box_new(com)) }
        };
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self).ResizeStarted)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemoveResizeStarted,
            ))
        }
    }
    pub(crate) fn ResizeCompleted<F>(
        &self,
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(windows_core::Ref<CoreWindow>, windows_core::Ref<windows_core::IInspectable>)
            + Send
            + Sync
            + 'static,
    {
        let handler: TypedEventHandler<CoreWindow, windows_core::IInspectable> = {
            let com = windows_core::imp::DelegateBox::<
                TypedEventHandler<CoreWindow, windows_core::IInspectable>,
                F,
            >::new(
                &TypedEventHandlerBox::<CoreWindow, windows_core::IInspectable, F>::VTABLE,
                handler,
            );
            unsafe { core::mem::transmute(windows_core::imp::box_new(com)) }
        };
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self).ResizeCompleted)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemoveResizeCompleted,
            ))
        }
    }
}
#[repr(C)]
pub struct ICoreWindow4_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub ResizeStarted: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveResizeStarted:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
    pub ResizeCompleted: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveResizeCompleted:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWindow5,
    ICoreWindow5_Vtbl,
    0x4b4ae1e1_2e6d_4eaa_bda1_1c5cc1bee141
);
impl ICoreWindow5 {
    pub(crate) fn DispatcherQueue(&self) -> windows_core::Result<DispatcherQueue> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).DispatcherQueue)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub(crate) fn ActivationMode(&self) -> windows_core::Result<CoreWindowActivationMode> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ActivationMode)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
}
#[repr(C)]
pub struct ICoreWindow5_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub DispatcherQueue: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub ActivationMode: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut CoreWindowActivationMode,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWindowEventArgs,
    ICoreWindowEventArgs_Vtbl,
    0x272b1ef3_c633_4da5_a26c_c6d0f56b29da
);
windows_core::imp::interface_hierarchy!(
    ICoreWindowEventArgs,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl ICoreWindowEventArgs {
    pub(crate) fn Handled(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Handled)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub(crate) fn SetHandled(&self, value: bool) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetHandled)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
}
#[repr(C)]
pub struct ICoreWindowEventArgs_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Handled:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetHandled:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWindowStatic,
    ICoreWindowStatic_Vtbl,
    0x4d239005_3c2a_41b1_9022_536bb9cf93b1
);
#[repr(C)]
pub struct ICoreWindowStatic_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub GetForCurrentThread: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWindowWithContext,
    ICoreWindowWithContext_Vtbl,
    0x9ac40241_3575_4c3b_af66_e8c529d4d06c
);
impl ICoreWindowWithContext {
    pub(crate) fn UIContext(&self) -> windows_core::Result<UIContext> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).UIContext)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
}
#[repr(C)]
pub struct ICoreWindowWithContext_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub UIContext: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IDispatcherQueue,
    IDispatcherQueue_Vtbl,
    0x603e88e4_a338_4ffe_a457_a5cfb9ceb899
);
#[repr(C)]
pub struct IDispatcherQueue_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    IDisplayRegion,
    IDisplayRegion_Vtbl,
    0xdb50c3a2_4094_5f47_8cb1_ea01ddafaa94
);
#[repr(C)]
pub struct IDisplayRegion_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    IEnteredBackgroundEventArgs,
    IEnteredBackgroundEventArgs_Vtbl,
    0xf722dcc2_9827_403d_aaed_ecca9ac17398
);
windows_core::imp::interface_hierarchy!(
    IEnteredBackgroundEventArgs,
    windows_core::IUnknown,
    windows_core::IInspectable
);
#[repr(C)]
pub struct IEnteredBackgroundEventArgs_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    IFindRelatedPackagesOptions,
    IFindRelatedPackagesOptions_Vtbl,
    0x41dd7eea_b335_521f_b96c_5ea07f5b7329
);
#[repr(C)]
pub struct IFindRelatedPackagesOptions_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    IFrameworkView,
    IFrameworkView_Vtbl,
    0xfaab5cd0_8924_45ac_ad0f_a08fae5d0324,
    b"Windows.ApplicationModel.Core.IFrameworkView"
);
windows_core::imp::interface_hierarchy!(
    IFrameworkView,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl IFrameworkView {
    pub(crate) fn Initialize<P0>(&self, applicationview: P0) -> windows_core::Result<()>
    where
        P0: windows_core::Param<CoreApplicationView>,
    {
        unsafe {
            (windows_core::Interface::vtable(self).Initialize)(
                windows_core::Interface::as_raw(self),
                applicationview.param().abi(),
            )
            .ok()
        }
    }
    pub(crate) fn SetWindow<P0>(&self, window: P0) -> windows_core::Result<()>
    where
        P0: windows_core::Param<CoreWindow>,
    {
        unsafe {
            (windows_core::Interface::vtable(self).SetWindow)(
                windows_core::Interface::as_raw(self),
                window.param().abi(),
            )
            .ok()
        }
    }
    pub(crate) fn Load(&self, entrypoint: &str) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).Load)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(&windows_core::HSTRING::from(entrypoint)),
            )
            .ok()
        }
    }
    pub(crate) fn Run(&self) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).Run)(windows_core::Interface::as_raw(self)).ok()
        }
    }
    pub(crate) fn Uninitialize(&self) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).Uninitialize)(windows_core::Interface::as_raw(
                self,
            ))
            .ok()
        }
    }
}
impl windows_core::RuntimeName for IFrameworkView {
    const NAME: &'static str = "Windows.ApplicationModel.Core.IFrameworkView";
}
pub trait IFrameworkView_Impl: windows_core::IUnknownImpl {
    fn Initialize(
        &self,
        applicationView: windows_core::Ref<CoreApplicationView>,
    ) -> windows_core::Result<()>;
    fn SetWindow(&self, window: windows_core::Ref<CoreWindow>) -> windows_core::Result<()>;
    fn Load(&self, entryPoint: &windows_core::HSTRING) -> windows_core::Result<()>;
    fn Run(&self) -> windows_core::Result<()>;
    fn Uninitialize(&self) -> windows_core::Result<()>;
}
impl IFrameworkView_Vtbl {
    pub(crate) const fn new<Identity: IFrameworkView_Impl, const OFFSET: isize>() -> Self {
        unsafe extern "system" fn Initialize<Identity: IFrameworkView_Impl, const OFFSET: isize>(
            this: *mut core::ffi::c_void,
            applicationview: *mut core::ffi::c_void,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                IFrameworkView_Impl::Initialize(this, core::mem::transmute_copy(&applicationview))
                    .into()
            }
        }
        unsafe extern "system" fn SetWindow<Identity: IFrameworkView_Impl, const OFFSET: isize>(
            this: *mut core::ffi::c_void,
            window: *mut core::ffi::c_void,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                IFrameworkView_Impl::SetWindow(this, core::mem::transmute_copy(&window)).into()
            }
        }
        unsafe extern "system" fn Load<Identity: IFrameworkView_Impl, const OFFSET: isize>(
            this: *mut core::ffi::c_void,
            entrypoint: *mut core::ffi::c_void,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                IFrameworkView_Impl::Load(this, &*(&raw const entrypoint).cast()).into()
            }
        }
        unsafe extern "system" fn Run<Identity: IFrameworkView_Impl, const OFFSET: isize>(
            this: *mut core::ffi::c_void,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                IFrameworkView_Impl::Run(this).into()
            }
        }
        unsafe extern "system" fn Uninitialize<
            Identity: IFrameworkView_Impl,
            const OFFSET: isize,
        >(
            this: *mut core::ffi::c_void,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                IFrameworkView_Impl::Uninitialize(this).into()
            }
        }
        Self {
            base__: windows_core::IInspectable_Vtbl::new::<Identity, OFFSET>(),
            Initialize: Initialize::<Identity, OFFSET>,
            SetWindow: SetWindow::<Identity, OFFSET>,
            Load: Load::<Identity, OFFSET>,
            Run: Run::<Identity, OFFSET>,
            Uninitialize: Uninitialize::<Identity, OFFSET>,
        }
    }
    pub(crate) fn matches(iid: &windows_core::GUID) -> bool {
        iid == &<IFrameworkView as windows_core::Interface>::IID
    }
}
#[repr(C)]
pub struct IFrameworkView_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Initialize: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub SetWindow: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Load: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Run: unsafe extern "system" fn(*mut core::ffi::c_void) -> windows_core::HRESULT,
    pub Uninitialize: unsafe extern "system" fn(*mut core::ffi::c_void) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IFrameworkViewSource,
    IFrameworkViewSource_Vtbl,
    0xcd770614_65c4_426c_9494_34fc43554862,
    b"Windows.ApplicationModel.Core.IFrameworkViewSource"
);
windows_core::imp::interface_hierarchy!(
    IFrameworkViewSource,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl IFrameworkViewSource {
    pub(crate) fn CreateView(&self) -> windows_core::Result<IFrameworkView> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CreateView)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
}
impl windows_core::RuntimeName for IFrameworkViewSource {
    const NAME: &'static str = "Windows.ApplicationModel.Core.IFrameworkViewSource";
}
pub trait IFrameworkViewSource_Impl: windows_core::IUnknownImpl {
    fn CreateView(&self) -> windows_core::Result<IFrameworkView>;
}
impl IFrameworkViewSource_Vtbl {
    pub(crate) const fn new<Identity: IFrameworkViewSource_Impl, const OFFSET: isize>() -> Self {
        unsafe extern "system" fn CreateView<
            Identity: IFrameworkViewSource_Impl,
            const OFFSET: isize,
        >(
            this: *mut core::ffi::c_void,
            result__: *mut *mut core::ffi::c_void,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                match IFrameworkViewSource_Impl::CreateView(this) {
                    Ok(ok__) => {
                        core::ptr::write(result__.cast(), ok__);
                        windows_core::HRESULT(0)
                    }
                    Err(err) => {
                        result__.write_bytes(0, 1);
                        err.into()
                    }
                }
            }
        }
        Self {
            base__: windows_core::IInspectable_Vtbl::new::<Identity, OFFSET>(),
            CreateView: CreateView::<Identity, OFFSET>,
        }
    }
    pub(crate) fn matches(iid: &windows_core::GUID) -> bool {
        iid == &<IFrameworkViewSource as windows_core::Interface>::IID
    }
}
#[repr(C)]
pub struct IFrameworkViewSource_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub CreateView: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IGameController,
    IGameController_Vtbl,
    0x1baf6522_5f64_42c5_8267_b9fe2215bfbd
);
windows_core::imp::interface_hierarchy!(
    IGameController,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl IGameController {
    pub(crate) fn HeadsetConnected<F>(
        &self,
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(windows_core::Ref<Self>, windows_core::Ref<Headset>) + Send + Sync + 'static,
    {
        let handler: TypedEventHandler<Self, Headset> = {
            let com = windows_core::imp::DelegateBox::<TypedEventHandler<Self, Headset>, F>::new(
                &TypedEventHandlerBox::<Self, Headset, F>::VTABLE,
                handler,
            );
            unsafe { core::mem::transmute(windows_core::imp::box_new(com)) }
        };
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self).HeadsetConnected)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemoveHeadsetConnected,
            ))
        }
    }
    pub(crate) fn HeadsetDisconnected<F>(
        &self,
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(windows_core::Ref<Self>, windows_core::Ref<Headset>) + Send + Sync + 'static,
    {
        let handler: TypedEventHandler<Self, Headset> = {
            let com = windows_core::imp::DelegateBox::<TypedEventHandler<Self, Headset>, F>::new(
                &TypedEventHandlerBox::<Self, Headset, F>::VTABLE,
                handler,
            );
            unsafe { core::mem::transmute(windows_core::imp::box_new(com)) }
        };
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self).HeadsetDisconnected)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemoveHeadsetDisconnected,
            ))
        }
    }
    pub(crate) fn UserChanged<F>(
        &self,
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(windows_core::Ref<Self>, windows_core::Ref<UserChangedEventArgs>)
            + Send
            + Sync
            + 'static,
    {
        let handler: TypedEventHandler<Self, UserChangedEventArgs> = {
            let com = windows_core::imp::DelegateBox::<
                TypedEventHandler<Self, UserChangedEventArgs>,
                F,
            >::new(
                &TypedEventHandlerBox::<Self, UserChangedEventArgs, F>::VTABLE,
                handler,
            );
            unsafe { core::mem::transmute(windows_core::imp::box_new(com)) }
        };
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self).UserChanged)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemoveUserChanged,
            ))
        }
    }
    pub(crate) fn Headset(&self) -> windows_core::Result<Headset> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Headset)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub(crate) fn IsWireless(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).IsWireless)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub(crate) fn User(&self) -> windows_core::Result<User> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).User)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
}
#[repr(C)]
pub struct IGameController_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub HeadsetConnected: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveHeadsetConnected:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
    pub HeadsetDisconnected: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveHeadsetDisconnected:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
    pub UserChanged: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveUserChanged:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
    pub Headset: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub IsWireless:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub User: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IGameControllerBatteryInfo,
    IGameControllerBatteryInfo_Vtbl,
    0xdcecc681_3963_4da6_955d_553f3b6f6161
);
windows_core::imp::interface_hierarchy!(
    IGameControllerBatteryInfo,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl IGameControllerBatteryInfo {
    pub(crate) fn TryGetBatteryReport(&self) -> windows_core::Result<BatteryReport> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).TryGetBatteryReport)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
}
#[repr(C)]
pub struct IGameControllerBatteryInfo_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub TryGetBatteryReport: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IGamepad,
    IGamepad_Vtbl,
    0xbc7bb43c_0a69_3903_9e9d_a50f86a45de5
);
impl IGamepad {
    pub(crate) fn Vibration(&self) -> windows_core::Result<GamepadVibration> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Vibration)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub(crate) fn SetVibration(&self, value: GamepadVibration) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetVibration)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub(crate) fn GetCurrentReading(&self) -> windows_core::Result<GamepadReading> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).GetCurrentReading)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
}
#[repr(C)]
pub struct IGamepad_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Vibration: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut GamepadVibration,
    ) -> windows_core::HRESULT,
    pub SetVibration: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        GamepadVibration,
    ) -> windows_core::HRESULT,
    pub GetCurrentReading: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut GamepadReading,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IGamepad2,
    IGamepad2_Vtbl,
    0x3c1689bd_5915_4245_b0c0_c89fae0308ff
);
impl IGamepad2 {
    pub(crate) fn GetButtonLabel(
        &self,
        button: GamepadButtons,
    ) -> windows_core::Result<GameControllerButtonLabel> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).GetButtonLabel)(
                windows_core::Interface::as_raw(self),
                button,
                &mut result__,
            )
            .map(|| result__)
        }
    }
}
#[repr(C)]
pub struct IGamepad2_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub GetButtonLabel: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        GamepadButtons,
        *mut GameControllerButtonLabel,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IGamepadStatics,
    IGamepadStatics_Vtbl,
    0x8bbce529_d49c_39e9_9560_e47dde96b7c8
);
#[repr(C)]
pub struct IGamepadStatics_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub GamepadAdded: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveGamepadAdded:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
    pub GamepadRemoved: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveGamepadRemoved:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
    pub Gamepads: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IGamepadStatics2,
    IGamepadStatics2_Vtbl,
    0x42676dc5_0856_47c4_9213_b395504c3a3c
);
#[repr(C)]
pub struct IGamepadStatics2_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub FromGameController: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IGetActivationFactory,
    IGetActivationFactory_Vtbl,
    0x4edb8ee2_96dd_49a7_94f7_4607ddab8e3c
);
windows_core::imp::interface_hierarchy!(
    IGetActivationFactory,
    windows_core::IUnknown,
    windows_core::IInspectable
);
#[repr(C)]
pub struct IGetActivationFactory_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    IHeadset,
    IHeadset_Vtbl,
    0x3fd156ef_6925_3fa8_9181_029c5223ae3b
);
#[repr(C)]
pub struct IHeadset_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    IHostedViewClosingEventArgs,
    IHostedViewClosingEventArgs_Vtbl,
    0xd238943c_b24e_4790_acb5_3e4243c4ff87
);
#[repr(C)]
pub struct IHostedViewClosingEventArgs_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    IIdleDispatchedHandlerArgs,
    IIdleDispatchedHandlerArgs_Vtbl,
    0x98bb6a24_dc1c_43cb_b4ed_d1c0eb2391f3
);
#[repr(C)]
pub struct IIdleDispatchedHandlerArgs_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    IInputEnabledEventArgs,
    IInputEnabledEventArgs_Vtbl,
    0x80371d4f_2fd8_4c24_aa86_3163a87b4e5a
);
#[repr(C)]
pub struct IInputEnabledEventArgs_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    IKeyEventArgs,
    IKeyEventArgs_Vtbl,
    0x5ff5e930_2544_4a17_bd78_1f2fdebb106b
);
#[repr(C)]
pub struct IKeyEventArgs_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    ILeavingBackgroundEventArgs,
    ILeavingBackgroundEventArgs_Vtbl,
    0x39c6ec9a_ae6e_46f9_a07a_cfc23f88733e
);
windows_core::imp::interface_hierarchy!(
    ILeavingBackgroundEventArgs,
    windows_core::IUnknown,
    windows_core::IInspectable
);
#[repr(C)]
pub struct ILeavingBackgroundEventArgs_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    IMessageDialog,
    IMessageDialog_Vtbl,
    0x33f59b01_5325_43ab_9ab3_bdae440e4121
);
impl IMessageDialog {
    pub(crate) fn Title(&self) -> windows_core::Result<String> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Title)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| {
                let hstring: windows_core::HSTRING = core::mem::transmute(result__);
                hstring.to_string_lossy()
            })
        }
    }
    pub(crate) fn SetTitle(&self, value: &str) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetTitle)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(&windows_core::HSTRING::from(value)),
            )
            .ok()
        }
    }
    pub(crate) fn Commands(
        &self,
    ) -> windows_core::Result<windows_collections::IVector<IUICommand>> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Commands)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub(crate) fn DefaultCommandIndex(&self) -> windows_core::Result<u32> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).DefaultCommandIndex)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub(crate) fn SetDefaultCommandIndex(&self, value: u32) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetDefaultCommandIndex)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub(crate) fn CancelCommandIndex(&self) -> windows_core::Result<u32> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CancelCommandIndex)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub(crate) fn SetCancelCommandIndex(&self, value: u32) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetCancelCommandIndex)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub(crate) fn Content(&self) -> windows_core::Result<String> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Content)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| {
                let hstring: windows_core::HSTRING = core::mem::transmute(result__);
                hstring.to_string_lossy()
            })
        }
    }
    pub(crate) fn SetContent(&self, value: &str) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetContent)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(&windows_core::HSTRING::from(value)),
            )
            .ok()
        }
    }
    pub(crate) fn ShowAsync(
        &self,
    ) -> windows_core::Result<windows_future::IAsyncOperation<IUICommand>> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ShowAsync)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub(crate) fn Options(&self) -> windows_core::Result<MessageDialogOptions> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Options)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub(crate) fn SetOptions(&self, value: MessageDialogOptions) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetOptions)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
}
#[repr(C)]
pub struct IMessageDialog_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Title: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub SetTitle: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Commands: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub DefaultCommandIndex:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut u32) -> windows_core::HRESULT,
    pub SetDefaultCommandIndex:
        unsafe extern "system" fn(*mut core::ffi::c_void, u32) -> windows_core::HRESULT,
    pub CancelCommandIndex:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut u32) -> windows_core::HRESULT,
    pub SetCancelCommandIndex:
        unsafe extern "system" fn(*mut core::ffi::c_void, u32) -> windows_core::HRESULT,
    pub Content: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub SetContent: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub ShowAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Options: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut MessageDialogOptions,
    ) -> windows_core::HRESULT,
    pub SetOptions: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        MessageDialogOptions,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IMessageDialogFactory,
    IMessageDialogFactory_Vtbl,
    0x2d161777_a66f_4ea5_bb87_793ffa4941f2
);
#[repr(C)]
pub struct IMessageDialogFactory_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Create: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub CreateWithTitle: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IPackage,
    IPackage_Vtbl,
    0x163c792f_bd75_413c_bf23_b1fe7b95d825
);
impl IPackage {
    pub(crate) fn Id(&self) -> windows_core::Result<PackageId> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Id)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub(crate) fn InstalledLocation(&self) -> windows_core::Result<StorageFolder> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).InstalledLocation)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub(crate) fn IsFramework(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).IsFramework)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub(crate) fn Dependencies(
        &self,
    ) -> windows_core::Result<windows_collections::IVectorView<Package>> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Dependencies)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
}
#[repr(C)]
pub struct IPackage_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Id: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub InstalledLocation: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub IsFramework:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub Dependencies: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IPackage2,
    IPackage2_Vtbl,
    0xa6612fb6_7688_4ace_95fb_359538e7aa01
);
impl IPackage2 {
    pub(crate) fn DisplayName(&self) -> windows_core::Result<String> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).DisplayName)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| {
                let hstring: windows_core::HSTRING = core::mem::transmute(result__);
                hstring.to_string_lossy()
            })
        }
    }
    pub(crate) fn PublisherDisplayName(&self) -> windows_core::Result<String> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).PublisherDisplayName)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| {
                let hstring: windows_core::HSTRING = core::mem::transmute(result__);
                hstring.to_string_lossy()
            })
        }
    }
    pub(crate) fn Description(&self) -> windows_core::Result<String> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Description)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| {
                let hstring: windows_core::HSTRING = core::mem::transmute(result__);
                hstring.to_string_lossy()
            })
        }
    }
    pub(crate) fn Logo(&self) -> windows_core::Result<Uri> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Logo)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub(crate) fn IsResourcePackage(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).IsResourcePackage)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub(crate) fn IsBundle(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).IsBundle)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub(crate) fn IsDevelopmentMode(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).IsDevelopmentMode)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
}
#[repr(C)]
pub struct IPackage2_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub DisplayName: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub PublisherDisplayName: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Description: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Logo: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub IsResourcePackage:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub IsBundle:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub IsDevelopmentMode:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IPackage3,
    IPackage3_Vtbl,
    0x5f738b61_f86a_4917_93d1_f1ee9d3b35d9
);
impl IPackage3 {
    pub(crate) fn Status(&self) -> windows_core::Result<PackageStatus> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Status)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub(crate) fn InstalledDate(&self) -> windows_core::Result<windows_time::DateTime> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).InstalledDate)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub(crate) fn GetAppListEntriesAsync(
        &self,
    ) -> windows_core::Result<
        windows_future::IAsyncOperation<windows_collections::IVectorView<AppListEntry>>,
    > {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).GetAppListEntriesAsync)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
}
#[repr(C)]
pub struct IPackage3_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Status: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub InstalledDate: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut windows_time::DateTime,
    ) -> windows_core::HRESULT,
    pub GetAppListEntriesAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IPackage4,
    IPackage4_Vtbl,
    0x65aed1ae_b95b_450c_882b_6255187f397e
);
impl IPackage4 {
    pub(crate) fn SignatureKind(&self) -> windows_core::Result<PackageSignatureKind> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).SignatureKind)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub(crate) fn IsOptional(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).IsOptional)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub(crate) fn VerifyContentIntegrityAsync(
        &self,
    ) -> windows_core::Result<windows_future::IAsyncOperation<bool>> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).VerifyContentIntegrityAsync)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
}
#[repr(C)]
pub struct IPackage4_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub SignatureKind: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut PackageSignatureKind,
    ) -> windows_core::HRESULT,
    pub IsOptional:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub VerifyContentIntegrityAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IPackage5,
    IPackage5_Vtbl,
    0x0e842dd4_d9ac_45ed_9a1e_74ce056b2635
);
impl IPackage5 {
    pub(crate) fn GetContentGroupsAsync(
        &self,
    ) -> windows_core::Result<
        windows_future::IAsyncOperation<windows_collections::IVector<PackageContentGroup>>,
    > {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).GetContentGroupsAsync)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub(crate) fn GetContentGroupAsync(
        &self,
        name: &str,
    ) -> windows_core::Result<windows_future::IAsyncOperation<PackageContentGroup>> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).GetContentGroupAsync)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(&windows_core::HSTRING::from(name)),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub(crate) fn StageContentGroupsAsync<P0>(
        &self,
        names: P0,
    ) -> windows_core::Result<
        windows_future::IAsyncOperation<windows_collections::IVector<PackageContentGroup>>,
    >
    where
        P0: windows_core::Param<windows_collections::IIterable<windows_core::HSTRING>>,
    {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).StageContentGroupsAsync)(
                windows_core::Interface::as_raw(self),
                names.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub(crate) fn StageContentGroupsWithPriorityAsync<P0>(
        &self,
        names: P0,
        movetoheadofqueue: bool,
    ) -> windows_core::Result<
        windows_future::IAsyncOperation<windows_collections::IVector<PackageContentGroup>>,
    >
    where
        P0: windows_core::Param<windows_collections::IIterable<windows_core::HSTRING>>,
    {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).StageContentGroupsWithPriorityAsync)(
                windows_core::Interface::as_raw(self),
                names.param().abi(),
                movetoheadofqueue,
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub(crate) fn SetInUseAsync(
        &self,
        inuse: bool,
    ) -> windows_core::Result<windows_future::IAsyncOperation<bool>> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).SetInUseAsync)(
                windows_core::Interface::as_raw(self),
                inuse,
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
}
#[repr(C)]
pub struct IPackage5_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub GetContentGroupsAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub GetContentGroupAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub StageContentGroupsAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub StageContentGroupsWithPriorityAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        bool,
        *mut *mut core::ffi::c_void,
    )
        -> windows_core::HRESULT,
    pub SetInUseAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        bool,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IPackage6,
    IPackage6_Vtbl,
    0x8b1ad942_12d7_4754_ae4e_638cbc0e3a2e
);
impl IPackage6 {
    pub(crate) fn GetAppInstallerInfo(&self) -> windows_core::Result<AppInstallerInfo> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).GetAppInstallerInfo)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub(crate) fn CheckUpdateAvailabilityAsync(
        &self,
    ) -> windows_core::Result<windows_future::IAsyncOperation<PackageUpdateAvailabilityResult>>
    {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CheckUpdateAvailabilityAsync)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
}
#[repr(C)]
pub struct IPackage6_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub GetAppInstallerInfo: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub CheckUpdateAvailabilityAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IPackage7,
    IPackage7_Vtbl,
    0x86ff8d31_a2e4_45e0_9732_283a6d88fde1
);
impl IPackage7 {
    pub(crate) fn MutableLocation(&self) -> windows_core::Result<StorageFolder> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).MutableLocation)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub(crate) fn EffectiveLocation(&self) -> windows_core::Result<StorageFolder> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).EffectiveLocation)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
}
#[repr(C)]
pub struct IPackage7_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub MutableLocation: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub EffectiveLocation: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IPackage8,
    IPackage8_Vtbl,
    0x2c584f7b_ce2a_4be6_a093_77cfbb2a7ea1
);
impl IPackage8 {
    pub(crate) fn EffectiveExternalLocation(&self) -> windows_core::Result<StorageFolder> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).EffectiveExternalLocation)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub(crate) fn MachineExternalLocation(&self) -> windows_core::Result<StorageFolder> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).MachineExternalLocation)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub(crate) fn UserExternalLocation(&self) -> windows_core::Result<StorageFolder> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).UserExternalLocation)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub(crate) fn InstalledPath(&self) -> windows_core::Result<String> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).InstalledPath)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| {
                let hstring: windows_core::HSTRING = core::mem::transmute(result__);
                hstring.to_string_lossy()
            })
        }
    }
    pub(crate) fn MutablePath(&self) -> windows_core::Result<String> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).MutablePath)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| {
                let hstring: windows_core::HSTRING = core::mem::transmute(result__);
                hstring.to_string_lossy()
            })
        }
    }
    pub(crate) fn EffectivePath(&self) -> windows_core::Result<String> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).EffectivePath)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| {
                let hstring: windows_core::HSTRING = core::mem::transmute(result__);
                hstring.to_string_lossy()
            })
        }
    }
    pub(crate) fn EffectiveExternalPath(&self) -> windows_core::Result<String> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).EffectiveExternalPath)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| {
                let hstring: windows_core::HSTRING = core::mem::transmute(result__);
                hstring.to_string_lossy()
            })
        }
    }
    pub(crate) fn MachineExternalPath(&self) -> windows_core::Result<String> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).MachineExternalPath)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| {
                let hstring: windows_core::HSTRING = core::mem::transmute(result__);
                hstring.to_string_lossy()
            })
        }
    }
    pub(crate) fn UserExternalPath(&self) -> windows_core::Result<String> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).UserExternalPath)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| {
                let hstring: windows_core::HSTRING = core::mem::transmute(result__);
                hstring.to_string_lossy()
            })
        }
    }
    pub(crate) fn GetLogoAsRandomAccessStreamReference(
        &self,
        size: Size,
    ) -> windows_core::Result<RandomAccessStreamReference> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).GetLogoAsRandomAccessStreamReference)(
                windows_core::Interface::as_raw(self),
                size,
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub(crate) fn GetAppListEntries(
        &self,
    ) -> windows_core::Result<windows_collections::IVectorView<AppListEntry>> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).GetAppListEntries)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub(crate) fn IsStub(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).IsStub)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
}
#[repr(C)]
pub struct IPackage8_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub EffectiveExternalLocation: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub MachineExternalLocation: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub UserExternalLocation: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub InstalledPath: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub MutablePath: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub EffectivePath: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub EffectiveExternalPath: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub MachineExternalPath: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub UserExternalPath: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub GetLogoAsRandomAccessStreamReference: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        Size,
        *mut *mut core::ffi::c_void,
    )
        -> windows_core::HRESULT,
    pub GetAppListEntries: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub IsStub:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IPackage9,
    IPackage9_Vtbl,
    0xd5ab224f_d7e1_49ec_90ce_720cdbd02e9c
);
impl IPackage9 {
    pub(crate) fn FindRelatedPackages<P0>(
        &self,
        options: P0,
    ) -> windows_core::Result<windows_collections::IVector<Package>>
    where
        P0: windows_core::Param<FindRelatedPackagesOptions>,
    {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).FindRelatedPackages)(
                windows_core::Interface::as_raw(self),
                options.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub(crate) fn SourceUriSchemeName(&self) -> windows_core::Result<String> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).SourceUriSchemeName)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| {
                let hstring: windows_core::HSTRING = core::mem::transmute(result__);
                hstring.to_string_lossy()
            })
        }
    }
}
#[repr(C)]
pub struct IPackage9_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub FindRelatedPackages: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub SourceUriSchemeName: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IPackageContentGroup,
    IPackageContentGroup_Vtbl,
    0x8f62695d_120a_4798_b5e1_5800dda8f2e1
);
#[repr(C)]
pub struct IPackageContentGroup_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    IPackageId,
    IPackageId_Vtbl,
    0x1adb665e_37c7_4790_9980_dd7ae74e8bb2
);
#[repr(C)]
pub struct IPackageId_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    IPackageStatics,
    IPackageStatics_Vtbl,
    0x4e534bdf_2960_4878_97a4_9624deb72f2d
);
#[repr(C)]
pub struct IPackageStatics_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Current: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IPackageStatus,
    IPackageStatus_Vtbl,
    0x5fe74f71_a365_4c09_a02d_046d525ea1da
);
#[repr(C)]
pub struct IPackageStatus_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    IPackageUpdateAvailabilityResult,
    IPackageUpdateAvailabilityResult_Vtbl,
    0x114e5009_199a_48a1_a079_313c45634a71
);
#[repr(C)]
pub struct IPackageUpdateAvailabilityResult_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    IPackageWithMetadata,
    IPackageWithMetadata_Vtbl,
    0x95949780_1de9_40f2_b452_0de9f1910012
);
impl IPackageWithMetadata {
    pub(crate) fn InstallDate(&self) -> windows_core::Result<windows_time::DateTime> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).InstallDate)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub(crate) fn GetThumbnailToken(&self) -> windows_core::Result<String> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).GetThumbnailToken)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| {
                let hstring: windows_core::HSTRING = core::mem::transmute(result__);
                hstring.to_string_lossy()
            })
        }
    }
    pub(crate) fn Launch(&self, parameters: &str) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).Launch)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(&windows_core::HSTRING::from(parameters)),
            )
            .ok()
        }
    }
}
#[repr(C)]
pub struct IPackageWithMetadata_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub InstallDate: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut windows_time::DateTime,
    ) -> windows_core::HRESULT,
    pub GetThumbnailToken: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Launch: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IPointerEventArgs,
    IPointerEventArgs_Vtbl,
    0x920d9cb1_a5fc_4a21_8c09_49dfe6ffe25f
);
#[repr(C)]
pub struct IPointerEventArgs_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    IPropertySet,
    IPropertySet_Vtbl,
    0x8a43ed9f_f4e6_4421_acf9_1dab2986820c
);
windows_core::imp::interface_hierarchy!(
    IPropertySet,
    windows_core::IUnknown,
    windows_core::IInspectable
);
#[repr(C)]
pub struct IPropertySet_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    IQueryOptions,
    IQueryOptions_Vtbl,
    0x1e5e46ee_0f45_4838_a8e9_d0479d446c30
);
#[repr(C)]
pub struct IQueryOptions_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    IRandomAccessStream,
    IRandomAccessStream_Vtbl,
    0x905a0fe1_bc53_11df_8c49_001e4fc686da
);
windows_core::imp::interface_hierarchy!(
    IRandomAccessStream,
    windows_core::IUnknown,
    windows_core::IInspectable
);
#[repr(C)]
pub struct IRandomAccessStream_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    IRandomAccessStreamReference,
    IRandomAccessStreamReference_Vtbl,
    0x33ee3134_1dd6_4e3a_8067_d1c162e8642b
);
windows_core::imp::interface_hierarchy!(
    IRandomAccessStreamReference,
    windows_core::IUnknown,
    windows_core::IInspectable
);
#[repr(C)]
pub struct IRandomAccessStreamReference_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    IRandomAccessStreamWithContentType,
    IRandomAccessStreamWithContentType_Vtbl,
    0xcc254827_4b3d_438f_9232_10c76bc7e038
);
windows_core::imp::interface_hierarchy!(
    IRandomAccessStreamWithContentType,
    windows_core::IUnknown,
    windows_core::IInspectable
);
#[repr(C)]
pub struct IRandomAccessStreamWithContentType_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    ISetVersionRequest,
    ISetVersionRequest_Vtbl,
    0xb9c76b9b_1056_4e69_8330_162619956f9b
);
#[repr(C)]
pub struct ISetVersionRequest_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    ISplashScreen,
    ISplashScreen_Vtbl,
    0xca4d975c_d4d6_43f0_97c0_0833c6391c24
);
#[repr(C)]
pub struct ISplashScreen_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    IStorageFile,
    IStorageFile_Vtbl,
    0xfa3f6186_4214_428c_a64c_14c9ac7315ea
);
windows_core::imp::interface_hierarchy!(
    IStorageFile,
    windows_core::IUnknown,
    windows_core::IInspectable
);
#[repr(C)]
pub struct IStorageFile_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    IStorageFileQueryResult,
    IStorageFileQueryResult_Vtbl,
    0x52fda447_2baa_412c_b29f_d4b1778efa1e
);
#[repr(C)]
pub struct IStorageFileQueryResult_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    IStorageFolder,
    IStorageFolder_Vtbl,
    0x72d1cb78_b3ef_4f75_a80b_6fd9dae2944b
);
windows_core::imp::interface_hierarchy!(
    IStorageFolder,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl IStorageFolder {
    pub(crate) fn CreateFileAsyncOverloadDefaultOptions(
        &self,
        desiredname: &str,
    ) -> windows_core::Result<windows_future::IAsyncOperation<StorageFile>> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CreateFileAsyncOverloadDefaultOptions)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(&windows_core::HSTRING::from(desiredname)),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub(crate) fn CreateFileAsync(
        &self,
        desiredname: &str,
        options: CreationCollisionOption,
    ) -> windows_core::Result<windows_future::IAsyncOperation<StorageFile>> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CreateFileAsync)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(&windows_core::HSTRING::from(desiredname)),
                options,
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub(crate) fn CreateFolderAsyncOverloadDefaultOptions(
        &self,
        desiredname: &str,
    ) -> windows_core::Result<windows_future::IAsyncOperation<StorageFolder>> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CreateFolderAsyncOverloadDefaultOptions)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(&windows_core::HSTRING::from(desiredname)),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub(crate) fn CreateFolderAsync(
        &self,
        desiredname: &str,
        options: CreationCollisionOption,
    ) -> windows_core::Result<windows_future::IAsyncOperation<StorageFolder>> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CreateFolderAsync)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(&windows_core::HSTRING::from(desiredname)),
                options,
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub(crate) fn GetFileAsync(
        &self,
        name: &str,
    ) -> windows_core::Result<windows_future::IAsyncOperation<StorageFile>> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).GetFileAsync)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(&windows_core::HSTRING::from(name)),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub(crate) fn GetFolderAsync(
        &self,
        name: &str,
    ) -> windows_core::Result<windows_future::IAsyncOperation<StorageFolder>> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).GetFolderAsync)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(&windows_core::HSTRING::from(name)),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub(crate) fn GetItemAsync(
        &self,
        name: &str,
    ) -> windows_core::Result<windows_future::IAsyncOperation<IStorageItem>> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).GetItemAsync)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(&windows_core::HSTRING::from(name)),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub(crate) fn GetFilesAsyncOverloadDefaultOptionsStartAndCount(
        &self,
    ) -> windows_core::Result<
        windows_future::IAsyncOperation<windows_collections::IVectorView<StorageFile>>,
    > {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable (self) . GetFilesAsyncOverloadDefaultOptionsStartAndCount) (windows_core::Interface::as_raw (self) , & mut result__) . and_then (|| windows_core::imp::from_abi (result__))
        }
    }
    pub(crate) fn GetFoldersAsyncOverloadDefaultOptionsStartAndCount(
        &self,
    ) -> windows_core::Result<
        windows_future::IAsyncOperation<windows_collections::IVectorView<StorageFolder>>,
    > {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self)
                .GetFoldersAsyncOverloadDefaultOptionsStartAndCount)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub(crate) fn GetItemsAsyncOverloadDefaultStartAndCount(
        &self,
    ) -> windows_core::Result<
        windows_future::IAsyncOperation<windows_collections::IVectorView<IStorageItem>>,
    > {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).GetItemsAsyncOverloadDefaultStartAndCount)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
}
#[repr(C)]
pub struct IStorageFolder_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub CreateFileAsyncOverloadDefaultOptions: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    )
        -> windows_core::HRESULT,
    pub CreateFileAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        CreationCollisionOption,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub CreateFolderAsyncOverloadDefaultOptions: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    )
        -> windows_core::HRESULT,
    pub CreateFolderAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        CreationCollisionOption,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub GetFileAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub GetFolderAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub GetItemAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub GetFilesAsyncOverloadDefaultOptionsStartAndCount:
        unsafe extern "system" fn(
            *mut core::ffi::c_void,
            *mut *mut core::ffi::c_void,
        ) -> windows_core::HRESULT,
    pub GetFoldersAsyncOverloadDefaultOptionsStartAndCount:
        unsafe extern "system" fn(
            *mut core::ffi::c_void,
            *mut *mut core::ffi::c_void,
        ) -> windows_core::HRESULT,
    pub GetItemsAsyncOverloadDefaultStartAndCount:
        unsafe extern "system" fn(
            *mut core::ffi::c_void,
            *mut *mut core::ffi::c_void,
        ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IStorageFolder2,
    IStorageFolder2_Vtbl,
    0xe827e8b9_08d9_4a8e_a0ac_fe5ed3cbbbd3
);
windows_core::imp::interface_hierarchy!(
    IStorageFolder2,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl IStorageFolder2 {
    pub(crate) fn TryGetItemAsync(
        &self,
        name: &str,
    ) -> windows_core::Result<windows_future::IAsyncOperation<IStorageItem>> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).TryGetItemAsync)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(&windows_core::HSTRING::from(name)),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
}
#[repr(C)]
pub struct IStorageFolder2_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub TryGetItemAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IStorageFolder3,
    IStorageFolder3_Vtbl,
    0x9f617899_bde1_4124_aeb3_b06ad96f98d4
);
impl IStorageFolder3 {
    pub(crate) fn TryGetChangeTracker(&self) -> windows_core::Result<StorageLibraryChangeTracker> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).TryGetChangeTracker)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
}
#[repr(C)]
pub struct IStorageFolder3_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub TryGetChangeTracker: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IStorageFolderQueryOperations,
    IStorageFolderQueryOperations_Vtbl,
    0xcb43ccc9_446b_4a4f_be97_757771be5203
);
windows_core::imp::interface_hierarchy!(
    IStorageFolderQueryOperations,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl IStorageFolderQueryOperations {
    pub(crate) fn GetIndexedStateAsync(
        &self,
    ) -> windows_core::Result<windows_future::IAsyncOperation<IndexedState>> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).GetIndexedStateAsync)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub(crate) fn CreateFileQueryOverloadDefault(
        &self,
    ) -> windows_core::Result<StorageFileQueryResult> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CreateFileQueryOverloadDefault)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub(crate) fn CreateFileQuery(
        &self,
        query: CommonFileQuery,
    ) -> windows_core::Result<StorageFileQueryResult> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CreateFileQuery)(
                windows_core::Interface::as_raw(self),
                query,
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub(crate) fn CreateFileQueryWithOptions<P0>(
        &self,
        queryoptions: P0,
    ) -> windows_core::Result<StorageFileQueryResult>
    where
        P0: windows_core::Param<QueryOptions>,
    {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CreateFileQueryWithOptions)(
                windows_core::Interface::as_raw(self),
                queryoptions.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub(crate) fn CreateFolderQueryOverloadDefault(
        &self,
    ) -> windows_core::Result<StorageFolderQueryResult> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CreateFolderQueryOverloadDefault)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub(crate) fn CreateFolderQuery(
        &self,
        query: CommonFolderQuery,
    ) -> windows_core::Result<StorageFolderQueryResult> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CreateFolderQuery)(
                windows_core::Interface::as_raw(self),
                query,
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub(crate) fn CreateFolderQueryWithOptions<P0>(
        &self,
        queryoptions: P0,
    ) -> windows_core::Result<StorageFolderQueryResult>
    where
        P0: windows_core::Param<QueryOptions>,
    {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CreateFolderQueryWithOptions)(
                windows_core::Interface::as_raw(self),
                queryoptions.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub(crate) fn CreateItemQuery(&self) -> windows_core::Result<StorageItemQueryResult> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CreateItemQuery)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub(crate) fn CreateItemQueryWithOptions<P0>(
        &self,
        queryoptions: P0,
    ) -> windows_core::Result<StorageItemQueryResult>
    where
        P0: windows_core::Param<QueryOptions>,
    {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CreateItemQueryWithOptions)(
                windows_core::Interface::as_raw(self),
                queryoptions.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub(crate) fn GetFilesAsync(
        &self,
        query: CommonFileQuery,
        startindex: u32,
        maxitemstoretrieve: u32,
    ) -> windows_core::Result<
        windows_future::IAsyncOperation<windows_collections::IVectorView<StorageFile>>,
    > {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).GetFilesAsync)(
                windows_core::Interface::as_raw(self),
                query,
                startindex,
                maxitemstoretrieve,
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub(crate) fn GetFilesAsyncOverloadDefaultStartAndCount(
        &self,
        query: CommonFileQuery,
    ) -> windows_core::Result<
        windows_future::IAsyncOperation<windows_collections::IVectorView<StorageFile>>,
    > {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).GetFilesAsyncOverloadDefaultStartAndCount)(
                windows_core::Interface::as_raw(self),
                query,
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub(crate) fn GetFoldersAsync(
        &self,
        query: CommonFolderQuery,
        startindex: u32,
        maxitemstoretrieve: u32,
    ) -> windows_core::Result<
        windows_future::IAsyncOperation<windows_collections::IVectorView<StorageFolder>>,
    > {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).GetFoldersAsync)(
                windows_core::Interface::as_raw(self),
                query,
                startindex,
                maxitemstoretrieve,
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub(crate) fn GetFoldersAsyncOverloadDefaultStartAndCount(
        &self,
        query: CommonFolderQuery,
    ) -> windows_core::Result<
        windows_future::IAsyncOperation<windows_collections::IVectorView<StorageFolder>>,
    > {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).GetFoldersAsyncOverloadDefaultStartAndCount)(
                windows_core::Interface::as_raw(self),
                query,
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub(crate) fn GetItemsAsync(
        &self,
        startindex: u32,
        maxitemstoretrieve: u32,
    ) -> windows_core::Result<
        windows_future::IAsyncOperation<windows_collections::IVectorView<IStorageItem>>,
    > {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).GetItemsAsync)(
                windows_core::Interface::as_raw(self),
                startindex,
                maxitemstoretrieve,
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub(crate) fn AreQueryOptionsSupported<P0>(
        &self,
        queryoptions: P0,
    ) -> windows_core::Result<bool>
    where
        P0: windows_core::Param<QueryOptions>,
    {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).AreQueryOptionsSupported)(
                windows_core::Interface::as_raw(self),
                queryoptions.param().abi(),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub(crate) fn IsCommonFolderQuerySupported(
        &self,
        query: CommonFolderQuery,
    ) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).IsCommonFolderQuerySupported)(
                windows_core::Interface::as_raw(self),
                query,
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub(crate) fn IsCommonFileQuerySupported(
        &self,
        query: CommonFileQuery,
    ) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).IsCommonFileQuerySupported)(
                windows_core::Interface::as_raw(self),
                query,
                &mut result__,
            )
            .map(|| result__)
        }
    }
}
#[repr(C)]
pub struct IStorageFolderQueryOperations_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub GetIndexedStateAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub CreateFileQueryOverloadDefault: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub CreateFileQuery: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        CommonFileQuery,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub CreateFileQueryWithOptions: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub CreateFolderQueryOverloadDefault: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub CreateFolderQuery: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        CommonFolderQuery,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub CreateFolderQueryWithOptions: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub CreateItemQuery: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub CreateItemQueryWithOptions: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub GetFilesAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        CommonFileQuery,
        u32,
        u32,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub GetFilesAsyncOverloadDefaultStartAndCount:
        unsafe extern "system" fn(
            *mut core::ffi::c_void,
            CommonFileQuery,
            *mut *mut core::ffi::c_void,
        ) -> windows_core::HRESULT,
    pub GetFoldersAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        CommonFolderQuery,
        u32,
        u32,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub GetFoldersAsyncOverloadDefaultStartAndCount:
        unsafe extern "system" fn(
            *mut core::ffi::c_void,
            CommonFolderQuery,
            *mut *mut core::ffi::c_void,
        ) -> windows_core::HRESULT,
    pub GetItemsAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        u32,
        u32,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub AreQueryOptionsSupported: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut bool,
    ) -> windows_core::HRESULT,
    pub IsCommonFolderQuerySupported: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        CommonFolderQuery,
        *mut bool,
    ) -> windows_core::HRESULT,
    pub IsCommonFileQuerySupported: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        CommonFileQuery,
        *mut bool,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IStorageFolderQueryResult,
    IStorageFolderQueryResult_Vtbl,
    0x6654c911_7d66_46fa_aecf_e4a4baa93ab8
);
#[repr(C)]
pub struct IStorageFolderQueryResult_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    IStorageFolderStatics,
    IStorageFolderStatics_Vtbl,
    0x08f327ff_85d5_48b9_aee9_28511e339f9f
);
#[repr(C)]
pub struct IStorageFolderStatics_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub GetFolderFromPathAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IStorageFolderStatics2,
    IStorageFolderStatics2_Vtbl,
    0xb4656dc3_71d2_467d_8b29_371f0f62bf6f
);
#[repr(C)]
pub struct IStorageFolderStatics2_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub GetFolderFromPathForUserAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IStorageItem,
    IStorageItem_Vtbl,
    0x4207a996_ca2f_42f7_bde8_8b10457a7f30
);
windows_core::imp::interface_hierarchy!(
    IStorageItem,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl IStorageItem {
    pub(crate) fn RenameAsyncOverloadDefaultOptions(
        &self,
        desiredname: &str,
    ) -> windows_core::Result<windows_future::IAsyncAction> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).RenameAsyncOverloadDefaultOptions)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(&windows_core::HSTRING::from(desiredname)),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub(crate) fn RenameAsync(
        &self,
        desiredname: &str,
        option: NameCollisionOption,
    ) -> windows_core::Result<windows_future::IAsyncAction> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).RenameAsync)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(&windows_core::HSTRING::from(desiredname)),
                option,
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub(crate) fn DeleteAsyncOverloadDefaultOptions(
        &self,
    ) -> windows_core::Result<windows_future::IAsyncAction> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).DeleteAsyncOverloadDefaultOptions)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub(crate) fn DeleteAsync(
        &self,
        option: StorageDeleteOption,
    ) -> windows_core::Result<windows_future::IAsyncAction> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).DeleteAsync)(
                windows_core::Interface::as_raw(self),
                option,
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub(crate) fn GetBasicPropertiesAsync(
        &self,
    ) -> windows_core::Result<windows_future::IAsyncOperation<BasicProperties>> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).GetBasicPropertiesAsync)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub(crate) fn Name(&self) -> windows_core::Result<String> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Name)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| {
                let hstring: windows_core::HSTRING = core::mem::transmute(result__);
                hstring.to_string_lossy()
            })
        }
    }
    pub(crate) fn Path(&self) -> windows_core::Result<String> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Path)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| {
                let hstring: windows_core::HSTRING = core::mem::transmute(result__);
                hstring.to_string_lossy()
            })
        }
    }
    pub(crate) fn Attributes(&self) -> windows_core::Result<FileAttributes> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Attributes)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub(crate) fn DateCreated(&self) -> windows_core::Result<windows_time::DateTime> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).DateCreated)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub(crate) fn IsOfType(&self, r#type: StorageItemTypes) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).IsOfType)(
                windows_core::Interface::as_raw(self),
                r#type,
                &mut result__,
            )
            .map(|| result__)
        }
    }
}
#[repr(C)]
pub struct IStorageItem_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub RenameAsyncOverloadDefaultOptions: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub RenameAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        NameCollisionOption,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub DeleteAsyncOverloadDefaultOptions: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub DeleteAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        StorageDeleteOption,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub GetBasicPropertiesAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Name: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Path: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Attributes: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut FileAttributes,
    ) -> windows_core::HRESULT,
    pub DateCreated: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut windows_time::DateTime,
    ) -> windows_core::HRESULT,
    pub IsOfType: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        StorageItemTypes,
        *mut bool,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IStorageItem2,
    IStorageItem2_Vtbl,
    0x53f926d2_083c_4283_b45b_81c007237e44
);
windows_core::imp::interface_hierarchy!(
    IStorageItem2,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl IStorageItem2 {
    pub(crate) fn GetParentAsync(
        &self,
    ) -> windows_core::Result<windows_future::IAsyncOperation<StorageFolder>> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).GetParentAsync)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub(crate) fn IsEqual<P0>(&self, item: P0) -> windows_core::Result<bool>
    where
        P0: windows_core::Param<IStorageItem>,
    {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).IsEqual)(
                windows_core::Interface::as_raw(self),
                item.param().abi(),
                &mut result__,
            )
            .map(|| result__)
        }
    }
}
#[repr(C)]
pub struct IStorageItem2_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub GetParentAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub IsEqual: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut bool,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IStorageItemContentProperties,
    IStorageItemContentProperties_Vtbl,
    0x05294bad_bc38_48bf_85d7_770e0e2ae0ba
);
#[repr(C)]
pub struct IStorageItemContentProperties_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    IStorageItemProperties,
    IStorageItemProperties_Vtbl,
    0x86664478_8029_46fe_a789_1c2f3e2ffb5c
);
windows_core::imp::interface_hierarchy!(
    IStorageItemProperties,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl IStorageItemProperties {
    pub(crate) fn GetThumbnailAsyncOverloadDefaultSizeDefaultOptions(
        &self,
        mode: ThumbnailMode,
    ) -> windows_core::Result<windows_future::IAsyncOperation<StorageItemThumbnail>> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self)
                .GetThumbnailAsyncOverloadDefaultSizeDefaultOptions)(
                windows_core::Interface::as_raw(self),
                mode,
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub(crate) fn GetThumbnailAsyncOverloadDefaultOptions(
        &self,
        mode: ThumbnailMode,
        requestedsize: u32,
    ) -> windows_core::Result<windows_future::IAsyncOperation<StorageItemThumbnail>> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).GetThumbnailAsyncOverloadDefaultOptions)(
                windows_core::Interface::as_raw(self),
                mode,
                requestedsize,
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub(crate) fn GetThumbnailAsync(
        &self,
        mode: ThumbnailMode,
        requestedsize: u32,
        options: ThumbnailOptions,
    ) -> windows_core::Result<windows_future::IAsyncOperation<StorageItemThumbnail>> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).GetThumbnailAsync)(
                windows_core::Interface::as_raw(self),
                mode,
                requestedsize,
                options,
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub(crate) fn DisplayName(&self) -> windows_core::Result<String> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).DisplayName)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| {
                let hstring: windows_core::HSTRING = core::mem::transmute(result__);
                hstring.to_string_lossy()
            })
        }
    }
    pub(crate) fn DisplayType(&self) -> windows_core::Result<String> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).DisplayType)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| {
                let hstring: windows_core::HSTRING = core::mem::transmute(result__);
                hstring.to_string_lossy()
            })
        }
    }
    pub(crate) fn FolderRelativeId(&self) -> windows_core::Result<String> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).FolderRelativeId)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| {
                let hstring: windows_core::HSTRING = core::mem::transmute(result__);
                hstring.to_string_lossy()
            })
        }
    }
    pub(crate) fn Properties(&self) -> windows_core::Result<StorageItemContentProperties> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Properties)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
}
#[repr(C)]
pub struct IStorageItemProperties_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub GetThumbnailAsyncOverloadDefaultSizeDefaultOptions:
        unsafe extern "system" fn(
            *mut core::ffi::c_void,
            ThumbnailMode,
            *mut *mut core::ffi::c_void,
        ) -> windows_core::HRESULT,
    pub GetThumbnailAsyncOverloadDefaultOptions: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        ThumbnailMode,
        u32,
        *mut *mut core::ffi::c_void,
    )
        -> windows_core::HRESULT,
    pub GetThumbnailAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        ThumbnailMode,
        u32,
        ThumbnailOptions,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub DisplayName: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub DisplayType: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub FolderRelativeId: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Properties: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IStorageItemProperties2,
    IStorageItemProperties2_Vtbl,
    0x8e86a951_04b9_4bd2_929d_fef3f71621d0
);
windows_core::imp::interface_hierarchy!(
    IStorageItemProperties2,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl IStorageItemProperties2 {
    pub(crate) fn GetScaledImageAsThumbnailAsyncOverloadDefaultSizeDefaultOptions(
        &self,
        mode: ThumbnailMode,
    ) -> windows_core::Result<windows_future::IAsyncOperation<StorageItemThumbnail>> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self)
                .GetScaledImageAsThumbnailAsyncOverloadDefaultSizeDefaultOptions)(
                windows_core::Interface::as_raw(self),
                mode,
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub(crate) fn GetScaledImageAsThumbnailAsyncOverloadDefaultOptions(
        &self,
        mode: ThumbnailMode,
        requestedsize: u32,
    ) -> windows_core::Result<windows_future::IAsyncOperation<StorageItemThumbnail>> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self)
                .GetScaledImageAsThumbnailAsyncOverloadDefaultOptions)(
                windows_core::Interface::as_raw(self),
                mode,
                requestedsize,
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub(crate) fn GetScaledImageAsThumbnailAsync(
        &self,
        mode: ThumbnailMode,
        requestedsize: u32,
        options: ThumbnailOptions,
    ) -> windows_core::Result<windows_future::IAsyncOperation<StorageItemThumbnail>> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).GetScaledImageAsThumbnailAsync)(
                windows_core::Interface::as_raw(self),
                mode,
                requestedsize,
                options,
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
}
#[repr(C)]
pub struct IStorageItemProperties2_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub GetScaledImageAsThumbnailAsyncOverloadDefaultSizeDefaultOptions:
        unsafe extern "system" fn(
            *mut core::ffi::c_void,
            ThumbnailMode,
            *mut *mut core::ffi::c_void,
        ) -> windows_core::HRESULT,
    pub GetScaledImageAsThumbnailAsyncOverloadDefaultOptions:
        unsafe extern "system" fn(
            *mut core::ffi::c_void,
            ThumbnailMode,
            u32,
            *mut *mut core::ffi::c_void,
        ) -> windows_core::HRESULT,
    pub GetScaledImageAsThumbnailAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        ThumbnailMode,
        u32,
        ThumbnailOptions,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IStorageItemPropertiesWithProvider,
    IStorageItemPropertiesWithProvider_Vtbl,
    0x861bf39b_6368_4dee_b40e_74684a5ce714
);
windows_core::imp::interface_hierarchy!(
    IStorageItemPropertiesWithProvider,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl IStorageItemPropertiesWithProvider {
    pub(crate) fn Provider(&self) -> windows_core::Result<StorageProvider> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Provider)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
}
#[repr(C)]
pub struct IStorageItemPropertiesWithProvider_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Provider: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IStorageItemQueryResult,
    IStorageItemQueryResult_Vtbl,
    0xe8948079_9d58_47b8_b2b2_41b07f4795f9
);
#[repr(C)]
pub struct IStorageItemQueryResult_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    IStorageLibraryChangeTracker,
    IStorageLibraryChangeTracker_Vtbl,
    0x9e157316_6073_44f6_9681_7492d1286c90
);
#[repr(C)]
pub struct IStorageLibraryChangeTracker_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    IStorageProvider,
    IStorageProvider_Vtbl,
    0xe705eed4_d478_47d6_ba46_1a8ebe114a20
);
#[repr(C)]
pub struct IStorageProvider_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    ISuspendingEventArgs,
    ISuspendingEventArgs_Vtbl,
    0x96061c05_2dba_4d08_b0bd_2b30a131c6aa
);
windows_core::imp::interface_hierarchy!(
    ISuspendingEventArgs,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl ISuspendingEventArgs {
    pub(crate) fn SuspendingOperation(&self) -> windows_core::Result<SuspendingOperation> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).SuspendingOperation)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
}
#[repr(C)]
pub struct ISuspendingEventArgs_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub SuspendingOperation: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ISuspendingOperation,
    ISuspendingOperation_Vtbl,
    0x9da4ca41_20e1_4e9b_9f65_a9f435340c3a
);
windows_core::imp::interface_hierarchy!(
    ISuspendingOperation,
    windows_core::IUnknown,
    windows_core::IInspectable
);
#[repr(C)]
pub struct ISuspendingOperation_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    ISystemNavigationManager,
    ISystemNavigationManager_Vtbl,
    0x93023118_cf50_42a6_9706_69107fa122e1
);
impl ISystemNavigationManager {
    pub(crate) fn BackRequested<F>(
        &self,
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(
                windows_core::Ref<windows_core::IInspectable>,
                windows_core::Ref<BackRequestedEventArgs>,
            ) + Send
            + Sync
            + 'static,
    {
        let handler: EventHandler<BackRequestedEventArgs> = {
            let com =
                windows_core::imp::DelegateBox::<EventHandler<BackRequestedEventArgs>, F>::new(
                    &EventHandlerBox::<BackRequestedEventArgs, F>::VTABLE,
                    handler,
                );
            unsafe { core::mem::transmute(windows_core::imp::box_new(com)) }
        };
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self).BackRequested)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemoveBackRequested,
            ))
        }
    }
}
#[repr(C)]
pub struct ISystemNavigationManager_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub BackRequested: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveBackRequested:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ISystemNavigationManager2,
    ISystemNavigationManager2_Vtbl,
    0x8c510401_67be_49ae_9509_671c1e54a389
);
impl ISystemNavigationManager2 {
    pub(crate) fn AppViewBackButtonVisibility(
        &self,
    ) -> windows_core::Result<AppViewBackButtonVisibility> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).AppViewBackButtonVisibility)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub(crate) fn SetAppViewBackButtonVisibility(
        &self,
        value: AppViewBackButtonVisibility,
    ) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetAppViewBackButtonVisibility)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
}
#[repr(C)]
pub struct ISystemNavigationManager2_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub AppViewBackButtonVisibility: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut AppViewBackButtonVisibility,
    ) -> windows_core::HRESULT,
    pub SetAppViewBackButtonVisibility: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        AppViewBackButtonVisibility,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ISystemNavigationManagerStatics,
    ISystemNavigationManagerStatics_Vtbl,
    0xdc52b5ce_bee0_4305_8c54_68228ed683b5
);
#[repr(C)]
pub struct ISystemNavigationManagerStatics_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub GetForCurrentView: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ITouchHitTestingEventArgs,
    ITouchHitTestingEventArgs_Vtbl,
    0x22f3b823_0b7c_424e_9df7_33d4f962931b
);
#[repr(C)]
pub struct ITouchHitTestingEventArgs_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    IUICommand,
    IUICommand_Vtbl,
    0x4ff93a75_4145_47ff_ac7f_dff1c1fa5b0f
);
windows_core::imp::interface_hierarchy!(
    IUICommand,
    windows_core::IUnknown,
    windows_core::IInspectable
);
#[repr(C)]
pub struct IUICommand_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    IUIContext,
    IUIContext_Vtbl,
    0xbb5cfacd_5bd8_59d0_a59e_1c17a4d6d243
);
#[repr(C)]
pub struct IUIContext_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    IUnhandledErrorDetectedEventArgs,
    IUnhandledErrorDetectedEventArgs_Vtbl,
    0x679ab78b_b336_4822_ac40_0d750f0b7a2b
);
#[repr(C)]
pub struct IUnhandledErrorDetectedEventArgs_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    IUriRuntimeClass,
    IUriRuntimeClass_Vtbl,
    0x9e365e57_48b2_4160_956f_c7385120bbfc
);
#[repr(C)]
pub struct IUriRuntimeClass_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    IUser,
    IUser_Vtbl,
    0xdf9a26c6_e746_4bcd_b5d4_120103c4209b
);
#[repr(C)]
pub struct IUser_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    IUserChangedEventArgs,
    IUserChangedEventArgs_Vtbl,
    0x086459dc_18c6_48db_bc99_724fb9203ccc
);
#[repr(C)]
pub struct IUserChangedEventArgs_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    IViewModePreferences,
    IViewModePreferences_Vtbl,
    0x878fcd3a_0b99_42c9_84d0_d3f1d403554b
);
#[repr(C)]
pub struct IViewModePreferences_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    IVisibilityChangedEventArgs,
    IVisibilityChangedEventArgs_Vtbl,
    0xbf9918ea_d801_4564_a495_b1e84f8ad085
);
#[repr(C)]
pub struct IVisibilityChangedEventArgs_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    IWindowActivatedEventArgs,
    IWindowActivatedEventArgs_Vtbl,
    0x179d65e7_4658_4cb6_aa13_41d094ea255e
);
#[repr(C)]
pub struct IWindowActivatedEventArgs_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    IWindowSizeChangedEventArgs,
    IWindowSizeChangedEventArgs_Vtbl,
    0x5a200ec7_0426_47dc_b86c_6f475915e451
);
impl IWindowSizeChangedEventArgs {
    pub(crate) fn Size(&self) -> windows_core::Result<Size> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Size)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
}
#[repr(C)]
pub struct IWindowSizeChangedEventArgs_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Size: unsafe extern "system" fn(*mut core::ffi::c_void, *mut Size) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IWindowingEnvironment,
    IWindowingEnvironment_Vtbl,
    0x264363c0_2a49_5417_b3ae_48a71c63a3bd
);
#[repr(C)]
pub struct IWindowingEnvironment_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_interface!(
    IdleDispatchedHandler,
    IdleDispatchedHandler_Vtbl,
    0xa42b0c24_7f21_4abc_99c1_8f01007f0880
);
impl windows_core::RuntimeType for IdleDispatchedHandler {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_interface::<Self>();
}
impl IdleDispatchedHandler {
    pub(crate) fn new<
        F: Fn(windows_core::Ref<IdleDispatchedHandlerArgs>) + Send + Sync + 'static,
    >(
        invoke: F,
    ) -> Self {
        let com = windows_core::imp::DelegateBox::<Self, F>::new(
            &IdleDispatchedHandlerBox::<F>::VTABLE,
            invoke,
        );
        unsafe { core::mem::transmute(windows_core::imp::box_new(com)) }
    }
}
#[repr(C)]
pub struct IdleDispatchedHandler_Vtbl {
    base__: windows_core::IUnknown_Vtbl,
    Invoke: unsafe extern "system" fn(
        this: *mut core::ffi::c_void,
        e: *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
struct IdleDispatchedHandlerBox<
    F: Fn(windows_core::Ref<IdleDispatchedHandlerArgs>) + Send + Sync + 'static,
>(core::marker::PhantomData<(fn() -> F,)>);
impl<F: Fn(windows_core::Ref<IdleDispatchedHandlerArgs>) + Send + Sync + 'static>
    IdleDispatchedHandlerBox<F>
{
    const VTABLE: IdleDispatchedHandler_Vtbl = IdleDispatchedHandler_Vtbl {
        base__: windows_core::IUnknown_Vtbl {
            QueryInterface:
                windows_core::imp::DelegateBox::<IdleDispatchedHandler, F>::QueryInterface,
            AddRef: windows_core::imp::DelegateBox::<IdleDispatchedHandler, F>::AddRef,
            Release: windows_core::imp::DelegateBox::<IdleDispatchedHandler, F>::Release,
        },
        Invoke: Self::Invoke,
    };
    unsafe extern "system" fn Invoke(
        this: *mut core::ffi::c_void,
        e: *mut core::ffi::c_void,
    ) -> windows_core::HRESULT {
        unsafe {
            let this = &*(this as *mut *mut core::ffi::c_void
                as *mut windows_core::imp::DelegateBox<IdleDispatchedHandler, F>);
            (this.invoke)(core::mem::transmute_copy(&e));
            windows_core::HRESULT(0)
        }
    }
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct IdleDispatchedHandlerArgs(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    IdleDispatchedHandlerArgs,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl windows_core::RuntimeType for IdleDispatchedHandlerArgs {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IIdleDispatchedHandlerArgs>();
}
unsafe impl windows_core::Interface for IdleDispatchedHandlerArgs {
    type Vtable = <IIdleDispatchedHandlerArgs as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IIdleDispatchedHandlerArgs as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl core::ops::Deref for IdleDispatchedHandlerArgs {
    type Target = IIdleDispatchedHandlerArgs;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
impl windows_core::RuntimeName for IdleDispatchedHandlerArgs {
    const NAME: &'static str = "Windows.UI.Core.IdleDispatchedHandlerArgs";
}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct IndexedState(pub i32);
impl IndexedState {
    pub const Unknown: Self = Self(0);
    pub const NotIndexed: Self = Self(1);
    pub const PartiallyIndexed: Self = Self(2);
    pub const FullyIndexed: Self = Self(3);
}
impl windows_core::imp::TypeKind for IndexedState {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for IndexedState {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::from_slice(b"enum(Windows.Storage.Search.IndexedState;i4)");
    const NAME: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::from_slice(b"Windows.Storage.Search.IndexedState");
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct InputEnabledEventArgs(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    InputEnabledEventArgs,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl windows_core::RuntimeType for InputEnabledEventArgs {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IInputEnabledEventArgs>();
}
unsafe impl windows_core::Interface for InputEnabledEventArgs {
    type Vtable = <IInputEnabledEventArgs as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IInputEnabledEventArgs as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl core::ops::Deref for InputEnabledEventArgs {
    type Target = IInputEnabledEventArgs;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
impl windows_core::RuntimeName for InputEnabledEventArgs {
    const NAME: &'static str = "Windows.UI.Core.InputEnabledEventArgs";
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct KeyEventArgs(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    KeyEventArgs,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl windows_core::RuntimeType for KeyEventArgs {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IKeyEventArgs>();
}
unsafe impl windows_core::Interface for KeyEventArgs {
    type Vtable = <IKeyEventArgs as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IKeyEventArgs as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl core::ops::Deref for KeyEventArgs {
    type Target = IKeyEventArgs;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
impl windows_core::RuntimeName for KeyEventArgs {
    const NAME: &'static str = "Windows.UI.Core.KeyEventArgs";
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LeavingBackgroundEventArgs(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    LeavingBackgroundEventArgs,
    windows_core::IUnknown,
    windows_core::IInspectable,
    ILeavingBackgroundEventArgs
);
impl windows_core::RuntimeType for LeavingBackgroundEventArgs {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, ILeavingBackgroundEventArgs>();
}
unsafe impl windows_core::Interface for LeavingBackgroundEventArgs {
    type Vtable = <ILeavingBackgroundEventArgs as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <ILeavingBackgroundEventArgs as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl core::ops::Deref for LeavingBackgroundEventArgs {
    type Target = ILeavingBackgroundEventArgs;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
impl windows_core::RuntimeName for LeavingBackgroundEventArgs {
    const NAME: &'static str = "Windows.ApplicationModel.LeavingBackgroundEventArgs";
}
unsafe impl Send for LeavingBackgroundEventArgs {}
unsafe impl Sync for LeavingBackgroundEventArgs {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MessageDialog(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    MessageDialog,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl MessageDialog {
    pub(crate) fn Create(content: &str) -> windows_core::Result<Self> {
        Self::IMessageDialogFactory(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Create)(
                windows_core::Interface::as_raw(this),
                core::mem::transmute_copy(&windows_core::HSTRING::from(content)),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        })
    }
    pub(crate) fn CreateWithTitle(content: &str, title: &str) -> windows_core::Result<Self> {
        Self::IMessageDialogFactory(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).CreateWithTitle)(
                windows_core::Interface::as_raw(this),
                core::mem::transmute_copy(&windows_core::HSTRING::from(content)),
                core::mem::transmute_copy(&windows_core::HSTRING::from(title)),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        })
    }
    fn IMessageDialogFactory<R, F: FnOnce(&IMessageDialogFactory) -> windows_core::Result<R>>(
        callback: F,
    ) -> windows_core::Result<R> {
        static SHARED: windows_core::imp::FactoryCache<MessageDialog, IMessageDialogFactory> =
            windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
}
impl windows_core::RuntimeType for MessageDialog {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IMessageDialog>();
}
unsafe impl windows_core::Interface for MessageDialog {
    type Vtable = <IMessageDialog as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IMessageDialog as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl core::ops::Deref for MessageDialog {
    type Target = IMessageDialog;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
impl windows_core::RuntimeName for MessageDialog {
    const NAME: &'static str = "Windows.UI.Popups.MessageDialog";
}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct MessageDialogOptions(pub u32);
impl MessageDialogOptions {
    pub const None: Self = Self(0);
    pub const AcceptUserInputAfterDelay: Self = Self(1);
}
impl windows_core::imp::TypeKind for MessageDialogOptions {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for MessageDialogOptions {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Windows.UI.Popups.MessageDialogOptions;u4)",
    );
    const NAME: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::from_slice(b"Windows.UI.Popups.MessageDialogOptions");
}
impl MessageDialogOptions {
    pub const fn contains(&self, other: Self) -> bool {
        self.0 & other.0 == other.0
    }
}
impl core::ops::BitOr for MessageDialogOptions {
    type Output = Self;
    fn bitor(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }
}
impl core::ops::BitAnd for MessageDialogOptions {
    type Output = Self;
    fn bitand(self, other: Self) -> Self {
        Self(self.0 & other.0)
    }
}
impl core::ops::BitOrAssign for MessageDialogOptions {
    fn bitor_assign(&mut self, other: Self) {
        self.0.bitor_assign(other.0);
    }
}
impl core::ops::BitAndAssign for MessageDialogOptions {
    fn bitand_assign(&mut self, other: Self) {
        self.0.bitand_assign(other.0);
    }
}
impl core::ops::Not for MessageDialogOptions {
    type Output = Self;
    fn not(self) -> Self {
        Self(self.0.not())
    }
}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct NameCollisionOption(pub i32);
impl NameCollisionOption {
    pub const GenerateUniqueName: Self = Self(0);
    pub const ReplaceExisting: Self = Self(1);
    pub const FailIfExists: Self = Self(2);
}
impl windows_core::imp::TypeKind for NameCollisionOption {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for NameCollisionOption {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::from_slice(b"enum(Windows.Storage.NameCollisionOption;i4)");
    const NAME: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::from_slice(b"Windows.Storage.NameCollisionOption");
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Package(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    Package,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl Package {
    pub(crate) fn Current() -> windows_core::Result<Self> {
        Self::IPackageStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Current)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        })
    }
    fn IPackageStatics<R, F: FnOnce(&IPackageStatics) -> windows_core::Result<R>>(
        callback: F,
    ) -> windows_core::Result<R> {
        static SHARED: windows_core::imp::FactoryCache<Package, IPackageStatics> =
            windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
}
impl windows_core::RuntimeType for Package {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IPackage>();
}
unsafe impl windows_core::Interface for Package {
    type Vtable = <IPackage as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IPackage as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl core::ops::Deref for Package {
    type Target = IPackage;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
impl windows_core::RuntimeName for Package {
    const NAME: &'static str = "Windows.ApplicationModel.Package";
}
unsafe impl Send for Package {}
unsafe impl Sync for Package {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PackageContentGroup(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    PackageContentGroup,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl windows_core::RuntimeType for PackageContentGroup {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IPackageContentGroup>();
}
unsafe impl windows_core::Interface for PackageContentGroup {
    type Vtable = <IPackageContentGroup as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IPackageContentGroup as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl core::ops::Deref for PackageContentGroup {
    type Target = IPackageContentGroup;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
impl windows_core::RuntimeName for PackageContentGroup {
    const NAME: &'static str = "Windows.ApplicationModel.PackageContentGroup";
}
unsafe impl Send for PackageContentGroup {}
unsafe impl Sync for PackageContentGroup {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PackageId(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    PackageId,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl windows_core::RuntimeType for PackageId {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IPackageId>();
}
unsafe impl windows_core::Interface for PackageId {
    type Vtable = <IPackageId as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IPackageId as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl core::ops::Deref for PackageId {
    type Target = IPackageId;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
impl windows_core::RuntimeName for PackageId {
    const NAME: &'static str = "Windows.ApplicationModel.PackageId";
}
unsafe impl Send for PackageId {}
unsafe impl Sync for PackageId {}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct PackageSignatureKind(pub i32);
impl PackageSignatureKind {
    pub const None: Self = Self(0);
    pub const Developer: Self = Self(1);
    pub const Enterprise: Self = Self(2);
    pub const Store: Self = Self(3);
    pub const System: Self = Self(4);
}
impl windows_core::imp::TypeKind for PackageSignatureKind {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for PackageSignatureKind {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Windows.ApplicationModel.PackageSignatureKind;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Windows.ApplicationModel.PackageSignatureKind",
    );
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PackageStatus(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    PackageStatus,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl windows_core::RuntimeType for PackageStatus {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IPackageStatus>();
}
unsafe impl windows_core::Interface for PackageStatus {
    type Vtable = <IPackageStatus as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IPackageStatus as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl core::ops::Deref for PackageStatus {
    type Target = IPackageStatus;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
impl windows_core::RuntimeName for PackageStatus {
    const NAME: &'static str = "Windows.ApplicationModel.PackageStatus";
}
unsafe impl Send for PackageStatus {}
unsafe impl Sync for PackageStatus {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PackageUpdateAvailabilityResult(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    PackageUpdateAvailabilityResult,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl windows_core::RuntimeType for PackageUpdateAvailabilityResult {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IPackageUpdateAvailabilityResult>();
}
unsafe impl windows_core::Interface for PackageUpdateAvailabilityResult {
    type Vtable = <IPackageUpdateAvailabilityResult as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID =
        <IPackageUpdateAvailabilityResult as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl core::ops::Deref for PackageUpdateAvailabilityResult {
    type Target = IPackageUpdateAvailabilityResult;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
impl windows_core::RuntimeName for PackageUpdateAvailabilityResult {
    const NAME: &'static str = "Windows.ApplicationModel.PackageUpdateAvailabilityResult";
}
unsafe impl Send for PackageUpdateAvailabilityResult {}
unsafe impl Sync for PackageUpdateAvailabilityResult {}
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Point {
    pub x: f32,
    pub y: f32,
}
impl windows_core::imp::TypeKind for Point {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for Point {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::from_slice(b"struct(Windows.Foundation.Point;f4;f4)");
    const NAME: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::from_slice(b"Windows.Foundation.Point");
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PointerEventArgs(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    PointerEventArgs,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl windows_core::RuntimeType for PointerEventArgs {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IPointerEventArgs>();
}
unsafe impl windows_core::Interface for PointerEventArgs {
    type Vtable = <IPointerEventArgs as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IPointerEventArgs as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl core::ops::Deref for PointerEventArgs {
    type Target = IPointerEventArgs;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
impl windows_core::RuntimeName for PointerEventArgs {
    const NAME: &'static str = "Windows.UI.Core.PointerEventArgs";
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct QueryOptions(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    QueryOptions,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl windows_core::RuntimeType for QueryOptions {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IQueryOptions>();
}
unsafe impl windows_core::Interface for QueryOptions {
    type Vtable = <IQueryOptions as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IQueryOptions as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl core::ops::Deref for QueryOptions {
    type Target = IQueryOptions;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
impl windows_core::RuntimeName for QueryOptions {
    const NAME: &'static str = "Windows.Storage.Search.QueryOptions";
}
unsafe impl Send for QueryOptions {}
unsafe impl Sync for QueryOptions {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RandomAccessStreamReference(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    RandomAccessStreamReference,
    windows_core::IUnknown,
    windows_core::IInspectable,
    IRandomAccessStreamReference
);
impl windows_core::RuntimeType for RandomAccessStreamReference {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IRandomAccessStreamReference>();
}
unsafe impl windows_core::Interface for RandomAccessStreamReference {
    type Vtable = <IRandomAccessStreamReference as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IRandomAccessStreamReference as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl core::ops::Deref for RandomAccessStreamReference {
    type Target = IRandomAccessStreamReference;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
impl windows_core::RuntimeName for RandomAccessStreamReference {
    const NAME: &'static str = "Windows.Storage.Streams.RandomAccessStreamReference";
}
unsafe impl Send for RandomAccessStreamReference {}
unsafe impl Sync for RandomAccessStreamReference {}
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}
impl windows_core::imp::TypeKind for Rect {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for Rect {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::from_slice(b"struct(Windows.Foundation.Rect;f4;f4;f4;f4)");
    const NAME: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::from_slice(b"Windows.Foundation.Rect");
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SetVersionRequest(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    SetVersionRequest,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl windows_core::RuntimeType for SetVersionRequest {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, ISetVersionRequest>();
}
unsafe impl windows_core::Interface for SetVersionRequest {
    type Vtable = <ISetVersionRequest as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <ISetVersionRequest as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl core::ops::Deref for SetVersionRequest {
    type Target = ISetVersionRequest;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
impl windows_core::RuntimeName for SetVersionRequest {
    const NAME: &'static str = "Windows.Storage.SetVersionRequest";
}
unsafe impl Send for SetVersionRequest {}
unsafe impl Sync for SetVersionRequest {}
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Size {
    pub width: f32,
    pub height: f32,
}
impl windows_core::imp::TypeKind for Size {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for Size {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::from_slice(b"struct(Windows.Foundation.Size;f4;f4)");
    const NAME: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::from_slice(b"Windows.Foundation.Size");
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SplashScreen(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    SplashScreen,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl windows_core::RuntimeType for SplashScreen {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, ISplashScreen>();
}
unsafe impl windows_core::Interface for SplashScreen {
    type Vtable = <ISplashScreen as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <ISplashScreen as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl core::ops::Deref for SplashScreen {
    type Target = ISplashScreen;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
impl windows_core::RuntimeName for SplashScreen {
    const NAME: &'static str = "Windows.ApplicationModel.Activation.SplashScreen";
}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct StorageDeleteOption(pub i32);
impl StorageDeleteOption {
    pub const Default: Self = Self(0);
    pub const PermanentDelete: Self = Self(1);
}
impl windows_core::imp::TypeKind for StorageDeleteOption {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for StorageDeleteOption {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::from_slice(b"enum(Windows.Storage.StorageDeleteOption;i4)");
    const NAME: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::from_slice(b"Windows.Storage.StorageDeleteOption");
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct StorageFile(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    StorageFile,
    windows_core::IUnknown,
    windows_core::IInspectable,
    IStorageFile
);
impl windows_core::RuntimeType for StorageFile {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IStorageFile>();
}
unsafe impl windows_core::Interface for StorageFile {
    type Vtable = <IStorageFile as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IStorageFile as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl core::ops::Deref for StorageFile {
    type Target = IStorageFile;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
impl windows_core::RuntimeName for StorageFile {
    const NAME: &'static str = "Windows.Storage.StorageFile";
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct StorageFileQueryResult(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    StorageFileQueryResult,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl windows_core::RuntimeType for StorageFileQueryResult {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IStorageFileQueryResult>();
}
unsafe impl windows_core::Interface for StorageFileQueryResult {
    type Vtable = <IStorageFileQueryResult as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IStorageFileQueryResult as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl core::ops::Deref for StorageFileQueryResult {
    type Target = IStorageFileQueryResult;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
impl windows_core::RuntimeName for StorageFileQueryResult {
    const NAME: &'static str = "Windows.Storage.Search.StorageFileQueryResult";
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct StorageFolder(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    StorageFolder,
    windows_core::IUnknown,
    windows_core::IInspectable,
    IStorageFolder
);
windows_core::imp::required_hierarchy!(
    StorageFolder,
    IStorageFolder2,
    IStorageFolderQueryOperations,
    IStorageItem,
    IStorageItem2,
    IStorageItemProperties,
    IStorageItemProperties2,
    IStorageItemPropertiesWithProvider
);
impl StorageFolder {
    pub(crate) fn GetFolderFromPathAsync(
        path: &str,
    ) -> windows_core::Result<windows_future::IAsyncOperation<Self>> {
        Self::IStorageFolderStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).GetFolderFromPathAsync)(
                windows_core::Interface::as_raw(this),
                core::mem::transmute_copy(&windows_core::HSTRING::from(path)),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        })
    }
    pub(crate) fn GetFolderFromPathForUserAsync<P0>(
        user: P0,
        path: &str,
    ) -> windows_core::Result<windows_future::IAsyncOperation<Self>>
    where
        P0: windows_core::Param<User>,
    {
        Self::IStorageFolderStatics2(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).GetFolderFromPathForUserAsync)(
                windows_core::Interface::as_raw(this),
                user.param().abi(),
                core::mem::transmute_copy(&windows_core::HSTRING::from(path)),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        })
    }
    fn IStorageFolderStatics<R, F: FnOnce(&IStorageFolderStatics) -> windows_core::Result<R>>(
        callback: F,
    ) -> windows_core::Result<R> {
        static SHARED: windows_core::imp::FactoryCache<StorageFolder, IStorageFolderStatics> =
            windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
    fn IStorageFolderStatics2<R, F: FnOnce(&IStorageFolderStatics2) -> windows_core::Result<R>>(
        callback: F,
    ) -> windows_core::Result<R> {
        static SHARED: windows_core::imp::FactoryCache<StorageFolder, IStorageFolderStatics2> =
            windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
}
impl windows_core::RuntimeType for StorageFolder {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IStorageFolder>();
}
unsafe impl windows_core::Interface for StorageFolder {
    type Vtable = <IStorageFolder as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IStorageFolder as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl core::ops::Deref for StorageFolder {
    type Target = IStorageFolder;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
impl windows_core::RuntimeName for StorageFolder {
    const NAME: &'static str = "Windows.Storage.StorageFolder";
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct StorageFolderQueryResult(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    StorageFolderQueryResult,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl windows_core::RuntimeType for StorageFolderQueryResult {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IStorageFolderQueryResult>();
}
unsafe impl windows_core::Interface for StorageFolderQueryResult {
    type Vtable = <IStorageFolderQueryResult as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IStorageFolderQueryResult as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl core::ops::Deref for StorageFolderQueryResult {
    type Target = IStorageFolderQueryResult;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
impl windows_core::RuntimeName for StorageFolderQueryResult {
    const NAME: &'static str = "Windows.Storage.Search.StorageFolderQueryResult";
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct StorageItemContentProperties(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    StorageItemContentProperties,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl windows_core::RuntimeType for StorageItemContentProperties {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IStorageItemContentProperties>();
}
unsafe impl windows_core::Interface for StorageItemContentProperties {
    type Vtable = <IStorageItemContentProperties as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IStorageItemContentProperties as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl core::ops::Deref for StorageItemContentProperties {
    type Target = IStorageItemContentProperties;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
impl windows_core::RuntimeName for StorageItemContentProperties {
    const NAME: &'static str = "Windows.Storage.FileProperties.StorageItemContentProperties";
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct StorageItemQueryResult(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    StorageItemQueryResult,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl windows_core::RuntimeType for StorageItemQueryResult {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IStorageItemQueryResult>();
}
unsafe impl windows_core::Interface for StorageItemQueryResult {
    type Vtable = <IStorageItemQueryResult as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IStorageItemQueryResult as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl core::ops::Deref for StorageItemQueryResult {
    type Target = IStorageItemQueryResult;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
impl windows_core::RuntimeName for StorageItemQueryResult {
    const NAME: &'static str = "Windows.Storage.Search.StorageItemQueryResult";
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct StorageItemThumbnail(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    StorageItemThumbnail,
    windows_core::IUnknown,
    windows_core::IInspectable,
    IRandomAccessStreamWithContentType
);
impl windows_core::RuntimeType for StorageItemThumbnail {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IRandomAccessStreamWithContentType>();
}
unsafe impl windows_core::Interface for StorageItemThumbnail {
    type Vtable = <IRandomAccessStreamWithContentType as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID =
        <IRandomAccessStreamWithContentType as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl core::ops::Deref for StorageItemThumbnail {
    type Target = IRandomAccessStreamWithContentType;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
impl windows_core::RuntimeName for StorageItemThumbnail {
    const NAME: &'static str = "Windows.Storage.FileProperties.StorageItemThumbnail";
}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct StorageItemTypes(pub u32);
impl StorageItemTypes {
    pub const None: Self = Self(0);
    pub const File: Self = Self(1);
    pub const Folder: Self = Self(2);
}
impl windows_core::imp::TypeKind for StorageItemTypes {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for StorageItemTypes {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::from_slice(b"enum(Windows.Storage.StorageItemTypes;u4)");
    const NAME: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::from_slice(b"Windows.Storage.StorageItemTypes");
}
impl StorageItemTypes {
    pub const fn contains(&self, other: Self) -> bool {
        self.0 & other.0 == other.0
    }
}
impl core::ops::BitOr for StorageItemTypes {
    type Output = Self;
    fn bitor(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }
}
impl core::ops::BitAnd for StorageItemTypes {
    type Output = Self;
    fn bitand(self, other: Self) -> Self {
        Self(self.0 & other.0)
    }
}
impl core::ops::BitOrAssign for StorageItemTypes {
    fn bitor_assign(&mut self, other: Self) {
        self.0.bitor_assign(other.0);
    }
}
impl core::ops::BitAndAssign for StorageItemTypes {
    fn bitand_assign(&mut self, other: Self) {
        self.0.bitand_assign(other.0);
    }
}
impl core::ops::Not for StorageItemTypes {
    type Output = Self;
    fn not(self) -> Self {
        Self(self.0.not())
    }
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct StorageLibraryChangeTracker(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    StorageLibraryChangeTracker,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl windows_core::RuntimeType for StorageLibraryChangeTracker {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IStorageLibraryChangeTracker>();
}
unsafe impl windows_core::Interface for StorageLibraryChangeTracker {
    type Vtable = <IStorageLibraryChangeTracker as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IStorageLibraryChangeTracker as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl core::ops::Deref for StorageLibraryChangeTracker {
    type Target = IStorageLibraryChangeTracker;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
impl windows_core::RuntimeName for StorageLibraryChangeTracker {
    const NAME: &'static str = "Windows.Storage.StorageLibraryChangeTracker";
}
unsafe impl Send for StorageLibraryChangeTracker {}
unsafe impl Sync for StorageLibraryChangeTracker {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct StorageProvider(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    StorageProvider,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl windows_core::RuntimeType for StorageProvider {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IStorageProvider>();
}
unsafe impl windows_core::Interface for StorageProvider {
    type Vtable = <IStorageProvider as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IStorageProvider as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl core::ops::Deref for StorageProvider {
    type Target = IStorageProvider;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
impl windows_core::RuntimeName for StorageProvider {
    const NAME: &'static str = "Windows.Storage.StorageProvider";
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SuspendingEventArgs(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    SuspendingEventArgs,
    windows_core::IUnknown,
    windows_core::IInspectable,
    ISuspendingEventArgs
);
impl windows_core::RuntimeType for SuspendingEventArgs {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, ISuspendingEventArgs>();
}
unsafe impl windows_core::Interface for SuspendingEventArgs {
    type Vtable = <ISuspendingEventArgs as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <ISuspendingEventArgs as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl core::ops::Deref for SuspendingEventArgs {
    type Target = ISuspendingEventArgs;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
impl windows_core::RuntimeName for SuspendingEventArgs {
    const NAME: &'static str = "Windows.ApplicationModel.SuspendingEventArgs";
}
unsafe impl Send for SuspendingEventArgs {}
unsafe impl Sync for SuspendingEventArgs {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SuspendingOperation(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    SuspendingOperation,
    windows_core::IUnknown,
    windows_core::IInspectable,
    ISuspendingOperation
);
impl windows_core::RuntimeType for SuspendingOperation {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, ISuspendingOperation>();
}
unsafe impl windows_core::Interface for SuspendingOperation {
    type Vtable = <ISuspendingOperation as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <ISuspendingOperation as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl core::ops::Deref for SuspendingOperation {
    type Target = ISuspendingOperation;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
impl windows_core::RuntimeName for SuspendingOperation {
    const NAME: &'static str = "Windows.ApplicationModel.SuspendingOperation";
}
unsafe impl Send for SuspendingOperation {}
unsafe impl Sync for SuspendingOperation {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SystemNavigationManager(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    SystemNavigationManager,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl SystemNavigationManager {
    pub(crate) fn GetForCurrentView() -> windows_core::Result<Self> {
        Self::ISystemNavigationManagerStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).GetForCurrentView)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        })
    }
    fn ISystemNavigationManagerStatics<
        R,
        F: FnOnce(&ISystemNavigationManagerStatics) -> windows_core::Result<R>,
    >(
        callback: F,
    ) -> windows_core::Result<R> {
        static SHARED: windows_core::imp::FactoryCache<
            SystemNavigationManager,
            ISystemNavigationManagerStatics,
        > = windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
}
impl windows_core::RuntimeType for SystemNavigationManager {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, ISystemNavigationManager>();
}
unsafe impl windows_core::Interface for SystemNavigationManager {
    type Vtable = <ISystemNavigationManager as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <ISystemNavigationManager as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl core::ops::Deref for SystemNavigationManager {
    type Target = ISystemNavigationManager;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
impl windows_core::RuntimeName for SystemNavigationManager {
    const NAME: &'static str = "Windows.UI.Core.SystemNavigationManager";
}
unsafe impl Send for SystemNavigationManager {}
unsafe impl Sync for SystemNavigationManager {}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct ThumbnailMode(pub i32);
impl ThumbnailMode {
    pub const PicturesView: Self = Self(0);
    pub const VideosView: Self = Self(1);
    pub const MusicView: Self = Self(2);
    pub const DocumentsView: Self = Self(3);
    pub const ListView: Self = Self(4);
    pub const SingleItem: Self = Self(5);
}
impl windows_core::imp::TypeKind for ThumbnailMode {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for ThumbnailMode {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Windows.Storage.FileProperties.ThumbnailMode;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::from_slice(b"Windows.Storage.FileProperties.ThumbnailMode");
}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct ThumbnailOptions(pub u32);
impl ThumbnailOptions {
    pub const None: Self = Self(0);
    pub const ReturnOnlyIfCached: Self = Self(1);
    pub const ResizeThumbnail: Self = Self(2);
    pub const UseCurrentScale: Self = Self(4);
}
impl windows_core::imp::TypeKind for ThumbnailOptions {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for ThumbnailOptions {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Windows.Storage.FileProperties.ThumbnailOptions;u4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Windows.Storage.FileProperties.ThumbnailOptions",
    );
}
impl ThumbnailOptions {
    pub const fn contains(&self, other: Self) -> bool {
        self.0 & other.0 == other.0
    }
}
impl core::ops::BitOr for ThumbnailOptions {
    type Output = Self;
    fn bitor(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }
}
impl core::ops::BitAnd for ThumbnailOptions {
    type Output = Self;
    fn bitand(self, other: Self) -> Self {
        Self(self.0 & other.0)
    }
}
impl core::ops::BitOrAssign for ThumbnailOptions {
    fn bitor_assign(&mut self, other: Self) {
        self.0.bitor_assign(other.0);
    }
}
impl core::ops::BitAndAssign for ThumbnailOptions {
    fn bitand_assign(&mut self, other: Self) {
        self.0.bitand_assign(other.0);
    }
}
impl core::ops::Not for ThumbnailOptions {
    type Output = Self;
    fn not(self) -> Self {
        Self(self.0.not())
    }
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TouchHitTestingEventArgs(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    TouchHitTestingEventArgs,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl windows_core::RuntimeType for TouchHitTestingEventArgs {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, ITouchHitTestingEventArgs>();
}
unsafe impl windows_core::Interface for TouchHitTestingEventArgs {
    type Vtable = <ITouchHitTestingEventArgs as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <ITouchHitTestingEventArgs as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl core::ops::Deref for TouchHitTestingEventArgs {
    type Target = ITouchHitTestingEventArgs;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
impl windows_core::RuntimeName for TouchHitTestingEventArgs {
    const NAME: &'static str = "Windows.UI.Core.TouchHitTestingEventArgs";
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TypedEventHandler<TSender, TResult>(
    windows_core::IUnknown,
    core::marker::PhantomData<TSender>,
    core::marker::PhantomData<TResult>,
)
where
    TSender: windows_core::RuntimeType + 'static,
    TResult: windows_core::RuntimeType + 'static;
unsafe impl<
    TSender: windows_core::RuntimeType + 'static,
    TResult: windows_core::RuntimeType + 'static,
> windows_core::Interface for TypedEventHandler<TSender, TResult>
{
    type Vtable = TypedEventHandler_Vtbl<TSender, TResult>;
    const IID: windows_core::GUID =
        windows_core::GUID::from_signature(<Self as windows_core::RuntimeType>::SIGNATURE);
}
impl<TSender: windows_core::RuntimeType + 'static, TResult: windows_core::RuntimeType + 'static>
    windows_core::RuntimeType for TypedEventHandler<TSender, TResult>
{
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::new()
        .push_slice(b"pinterface({9de1c534-6ae1-11e0-84e1-18a905bcc53f}")
        .push_slice(b";")
        .push_other(TSender::SIGNATURE)
        .push_slice(b";")
        .push_other(TResult::SIGNATURE)
        .push_slice(b")");
}
impl<TSender: windows_core::RuntimeType + 'static, TResult: windows_core::RuntimeType + 'static>
    TypedEventHandler<TSender, TResult>
{
    pub(crate) fn new<
        F: Fn(windows_core::Ref<TSender>, windows_core::Ref<TResult>) + Send + Sync + 'static,
    >(
        invoke: F,
    ) -> Self {
        let com = windows_core::imp::DelegateBox::<Self, F>::new(
            &TypedEventHandlerBox::<TSender, TResult, F>::VTABLE,
            invoke,
        );
        unsafe { core::mem::transmute(windows_core::imp::box_new(com)) }
    }
}
#[repr(C)]
pub struct TypedEventHandler_Vtbl<TSender, TResult>
where
    TSender: windows_core::RuntimeType + 'static,
    TResult: windows_core::RuntimeType + 'static,
{
    base__: windows_core::IUnknown_Vtbl,
    Invoke: unsafe extern "system" fn(
        this: *mut core::ffi::c_void,
        sender: windows_core::imp::AbiType<TSender>,
        args: windows_core::imp::AbiType<TResult>,
    ) -> windows_core::HRESULT,
    TSender: core::marker::PhantomData<TSender>,
    TResult: core::marker::PhantomData<TResult>,
}
struct TypedEventHandlerBox<
    TSender,
    TResult,
    F: Fn(windows_core::Ref<TSender>, windows_core::Ref<TResult>) + Send + Sync + 'static,
>(core::marker::PhantomData<(TSender, TResult, fn() -> F)>)
where
    TSender: windows_core::RuntimeType + 'static,
    TResult: windows_core::RuntimeType + 'static;
impl<
    TSender: windows_core::RuntimeType + 'static,
    TResult: windows_core::RuntimeType + 'static,
    F: Fn(windows_core::Ref<TSender>, windows_core::Ref<TResult>) + Send + Sync + 'static,
> TypedEventHandlerBox<TSender, TResult, F>
{
    const VTABLE : TypedEventHandler_Vtbl < TSender , TResult , > = TypedEventHandler_Vtbl::< TSender , TResult , > { base__ : windows_core::IUnknown_Vtbl { QueryInterface : windows_core::imp::DelegateBox::< TypedEventHandler < TSender , TResult > , F >::QueryInterface , AddRef : windows_core::imp::DelegateBox::< TypedEventHandler < TSender , TResult > , F >::AddRef , Release : windows_core::imp::DelegateBox::< TypedEventHandler < TSender , TResult > , F >::Release , } , Invoke : Self::Invoke , TSender : core::marker::PhantomData::< TSender > , TResult : core::marker::PhantomData::< TResult > } ;
    unsafe extern "system" fn Invoke(
        this: *mut core::ffi::c_void,
        sender: windows_core::imp::AbiType<TSender>,
        args: windows_core::imp::AbiType<TResult>,
    ) -> windows_core::HRESULT {
        unsafe {
            let this = &*(this as *mut *mut core::ffi::c_void
                as *mut windows_core::imp::DelegateBox<TypedEventHandler<TSender, TResult>, F>);
            (this.invoke)(
                core::mem::transmute_copy(&sender),
                core::mem::transmute_copy(&args),
            );
            windows_core::HRESULT(0)
        }
    }
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct UIContext(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    UIContext,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl windows_core::RuntimeType for UIContext {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IUIContext>();
}
unsafe impl windows_core::Interface for UIContext {
    type Vtable = <IUIContext as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IUIContext as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl core::ops::Deref for UIContext {
    type Target = IUIContext;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
impl windows_core::RuntimeName for UIContext {
    const NAME: &'static str = "Windows.UI.UIContext";
}
unsafe impl Send for UIContext {}
unsafe impl Sync for UIContext {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct UnhandledErrorDetectedEventArgs(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    UnhandledErrorDetectedEventArgs,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl windows_core::RuntimeType for UnhandledErrorDetectedEventArgs {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IUnhandledErrorDetectedEventArgs>();
}
unsafe impl windows_core::Interface for UnhandledErrorDetectedEventArgs {
    type Vtable = <IUnhandledErrorDetectedEventArgs as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID =
        <IUnhandledErrorDetectedEventArgs as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl core::ops::Deref for UnhandledErrorDetectedEventArgs {
    type Target = IUnhandledErrorDetectedEventArgs;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
impl windows_core::RuntimeName for UnhandledErrorDetectedEventArgs {
    const NAME: &'static str = "Windows.ApplicationModel.Core.UnhandledErrorDetectedEventArgs";
}
unsafe impl Send for UnhandledErrorDetectedEventArgs {}
unsafe impl Sync for UnhandledErrorDetectedEventArgs {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Uri(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(Uri, windows_core::IUnknown, windows_core::IInspectable);
impl windows_core::RuntimeType for Uri {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IUriRuntimeClass>();
}
unsafe impl windows_core::Interface for Uri {
    type Vtable = <IUriRuntimeClass as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IUriRuntimeClass as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl core::ops::Deref for Uri {
    type Target = IUriRuntimeClass;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
impl windows_core::RuntimeName for Uri {
    const NAME: &'static str = "Windows.Foundation.Uri";
}
unsafe impl Send for Uri {}
unsafe impl Sync for Uri {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct User(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(User, windows_core::IUnknown, windows_core::IInspectable);
impl windows_core::RuntimeType for User {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IUser>();
}
unsafe impl windows_core::Interface for User {
    type Vtable = <IUser as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IUser as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl core::ops::Deref for User {
    type Target = IUser;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
impl windows_core::RuntimeName for User {
    const NAME: &'static str = "Windows.System.User";
}
unsafe impl Send for User {}
unsafe impl Sync for User {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct UserChangedEventArgs(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    UserChangedEventArgs,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl windows_core::RuntimeType for UserChangedEventArgs {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IUserChangedEventArgs>();
}
unsafe impl windows_core::Interface for UserChangedEventArgs {
    type Vtable = <IUserChangedEventArgs as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IUserChangedEventArgs as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl core::ops::Deref for UserChangedEventArgs {
    type Target = IUserChangedEventArgs;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
impl windows_core::RuntimeName for UserChangedEventArgs {
    const NAME: &'static str = "Windows.System.UserChangedEventArgs";
}
unsafe impl Send for UserChangedEventArgs {}
unsafe impl Sync for UserChangedEventArgs {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ViewModePreferences(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    ViewModePreferences,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl windows_core::RuntimeType for ViewModePreferences {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IViewModePreferences>();
}
unsafe impl windows_core::Interface for ViewModePreferences {
    type Vtable = <IViewModePreferences as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IViewModePreferences as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl core::ops::Deref for ViewModePreferences {
    type Target = IViewModePreferences;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
impl windows_core::RuntimeName for ViewModePreferences {
    const NAME: &'static str = "Windows.UI.ViewManagement.ViewModePreferences";
}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct VirtualKey(pub i32);
impl VirtualKey {
    pub const None: Self = Self(0);
    pub const LeftButton: Self = Self(1);
    pub const RightButton: Self = Self(2);
    pub const Cancel: Self = Self(3);
    pub const MiddleButton: Self = Self(4);
    pub const XButton1: Self = Self(5);
    pub const XButton2: Self = Self(6);
    pub const Back: Self = Self(8);
    pub const Tab: Self = Self(9);
    pub const Clear: Self = Self(12);
    pub const Enter: Self = Self(13);
    pub const Shift: Self = Self(16);
    pub const Control: Self = Self(17);
    pub const Menu: Self = Self(18);
    pub const Pause: Self = Self(19);
    pub const CapitalLock: Self = Self(20);
    pub const Kana: Self = Self(21);
    pub const Hangul: Self = Self(21);
    pub const ImeOn: Self = Self(22);
    pub const Junja: Self = Self(23);
    pub const Final: Self = Self(24);
    pub const Hanja: Self = Self(25);
    pub const Kanji: Self = Self(25);
    pub const ImeOff: Self = Self(26);
    pub const Escape: Self = Self(27);
    pub const Convert: Self = Self(28);
    pub const NonConvert: Self = Self(29);
    pub const Accept: Self = Self(30);
    pub const ModeChange: Self = Self(31);
    pub const Space: Self = Self(32);
    pub const PageUp: Self = Self(33);
    pub const PageDown: Self = Self(34);
    pub const End: Self = Self(35);
    pub const Home: Self = Self(36);
    pub const Left: Self = Self(37);
    pub const Up: Self = Self(38);
    pub const Right: Self = Self(39);
    pub const Down: Self = Self(40);
    pub const Select: Self = Self(41);
    pub const Print: Self = Self(42);
    pub const Execute: Self = Self(43);
    pub const Snapshot: Self = Self(44);
    pub const Insert: Self = Self(45);
    pub const Delete: Self = Self(46);
    pub const Help: Self = Self(47);
    pub const Number0: Self = Self(48);
    pub const Number1: Self = Self(49);
    pub const Number2: Self = Self(50);
    pub const Number3: Self = Self(51);
    pub const Number4: Self = Self(52);
    pub const Number5: Self = Self(53);
    pub const Number6: Self = Self(54);
    pub const Number7: Self = Self(55);
    pub const Number8: Self = Self(56);
    pub const Number9: Self = Self(57);
    pub const A: Self = Self(65);
    pub const B: Self = Self(66);
    pub const C: Self = Self(67);
    pub const D: Self = Self(68);
    pub const E: Self = Self(69);
    pub const F: Self = Self(70);
    pub const G: Self = Self(71);
    pub const H: Self = Self(72);
    pub const I: Self = Self(73);
    pub const J: Self = Self(74);
    pub const K: Self = Self(75);
    pub const L: Self = Self(76);
    pub const M: Self = Self(77);
    pub const N: Self = Self(78);
    pub const O: Self = Self(79);
    pub const P: Self = Self(80);
    pub const Q: Self = Self(81);
    pub const R: Self = Self(82);
    pub const S: Self = Self(83);
    pub const T: Self = Self(84);
    pub const U: Self = Self(85);
    pub const V: Self = Self(86);
    pub const W: Self = Self(87);
    pub const X: Self = Self(88);
    pub const Y: Self = Self(89);
    pub const Z: Self = Self(90);
    pub const LeftWindows: Self = Self(91);
    pub const RightWindows: Self = Self(92);
    pub const Application: Self = Self(93);
    pub const Sleep: Self = Self(95);
    pub const NumberPad0: Self = Self(96);
    pub const NumberPad1: Self = Self(97);
    pub const NumberPad2: Self = Self(98);
    pub const NumberPad3: Self = Self(99);
    pub const NumberPad4: Self = Self(100);
    pub const NumberPad5: Self = Self(101);
    pub const NumberPad6: Self = Self(102);
    pub const NumberPad7: Self = Self(103);
    pub const NumberPad8: Self = Self(104);
    pub const NumberPad9: Self = Self(105);
    pub const Multiply: Self = Self(106);
    pub const Add: Self = Self(107);
    pub const Separator: Self = Self(108);
    pub const Subtract: Self = Self(109);
    pub const Decimal: Self = Self(110);
    pub const Divide: Self = Self(111);
    pub const F1: Self = Self(112);
    pub const F2: Self = Self(113);
    pub const F3: Self = Self(114);
    pub const F4: Self = Self(115);
    pub const F5: Self = Self(116);
    pub const F6: Self = Self(117);
    pub const F7: Self = Self(118);
    pub const F8: Self = Self(119);
    pub const F9: Self = Self(120);
    pub const F10: Self = Self(121);
    pub const F11: Self = Self(122);
    pub const F12: Self = Self(123);
    pub const F13: Self = Self(124);
    pub const F14: Self = Self(125);
    pub const F15: Self = Self(126);
    pub const F16: Self = Self(127);
    pub const F17: Self = Self(128);
    pub const F18: Self = Self(129);
    pub const F19: Self = Self(130);
    pub const F20: Self = Self(131);
    pub const F21: Self = Self(132);
    pub const F22: Self = Self(133);
    pub const F23: Self = Self(134);
    pub const F24: Self = Self(135);
    pub const NavigationView: Self = Self(136);
    pub const NavigationMenu: Self = Self(137);
    pub const NavigationUp: Self = Self(138);
    pub const NavigationDown: Self = Self(139);
    pub const NavigationLeft: Self = Self(140);
    pub const NavigationRight: Self = Self(141);
    pub const NavigationAccept: Self = Self(142);
    pub const NavigationCancel: Self = Self(143);
    pub const NumberKeyLock: Self = Self(144);
    pub const Scroll: Self = Self(145);
    pub const LeftShift: Self = Self(160);
    pub const RightShift: Self = Self(161);
    pub const LeftControl: Self = Self(162);
    pub const RightControl: Self = Self(163);
    pub const LeftMenu: Self = Self(164);
    pub const RightMenu: Self = Self(165);
    pub const GoBack: Self = Self(166);
    pub const GoForward: Self = Self(167);
    pub const Refresh: Self = Self(168);
    pub const Stop: Self = Self(169);
    pub const Search: Self = Self(170);
    pub const Favorites: Self = Self(171);
    pub const GoHome: Self = Self(172);
    pub const GamepadA: Self = Self(195);
    pub const GamepadB: Self = Self(196);
    pub const GamepadX: Self = Self(197);
    pub const GamepadY: Self = Self(198);
    pub const GamepadRightShoulder: Self = Self(199);
    pub const GamepadLeftShoulder: Self = Self(200);
    pub const GamepadLeftTrigger: Self = Self(201);
    pub const GamepadRightTrigger: Self = Self(202);
    pub const GamepadDPadUp: Self = Self(203);
    pub const GamepadDPadDown: Self = Self(204);
    pub const GamepadDPadLeft: Self = Self(205);
    pub const GamepadDPadRight: Self = Self(206);
    pub const GamepadMenu: Self = Self(207);
    pub const GamepadView: Self = Self(208);
    pub const GamepadLeftThumbstickButton: Self = Self(209);
    pub const GamepadRightThumbstickButton: Self = Self(210);
    pub const GamepadLeftThumbstickUp: Self = Self(211);
    pub const GamepadLeftThumbstickDown: Self = Self(212);
    pub const GamepadLeftThumbstickRight: Self = Self(213);
    pub const GamepadLeftThumbstickLeft: Self = Self(214);
    pub const GamepadRightThumbstickUp: Self = Self(215);
    pub const GamepadRightThumbstickDown: Self = Self(216);
    pub const GamepadRightThumbstickRight: Self = Self(217);
    pub const GamepadRightThumbstickLeft: Self = Self(218);
}
impl windows_core::imp::TypeKind for VirtualKey {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for VirtualKey {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::from_slice(b"enum(Windows.System.VirtualKey;i4)");
    const NAME: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::from_slice(b"Windows.System.VirtualKey");
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct VisibilityChangedEventArgs(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    VisibilityChangedEventArgs,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl windows_core::RuntimeType for VisibilityChangedEventArgs {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IVisibilityChangedEventArgs>();
}
unsafe impl windows_core::Interface for VisibilityChangedEventArgs {
    type Vtable = <IVisibilityChangedEventArgs as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IVisibilityChangedEventArgs as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl core::ops::Deref for VisibilityChangedEventArgs {
    type Target = IVisibilityChangedEventArgs;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
impl windows_core::RuntimeName for VisibilityChangedEventArgs {
    const NAME: &'static str = "Windows.UI.Core.VisibilityChangedEventArgs";
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct WindowActivatedEventArgs(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    WindowActivatedEventArgs,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl windows_core::RuntimeType for WindowActivatedEventArgs {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IWindowActivatedEventArgs>();
}
unsafe impl windows_core::Interface for WindowActivatedEventArgs {
    type Vtable = <IWindowActivatedEventArgs as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IWindowActivatedEventArgs as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl core::ops::Deref for WindowActivatedEventArgs {
    type Target = IWindowActivatedEventArgs;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
impl windows_core::RuntimeName for WindowActivatedEventArgs {
    const NAME: &'static str = "Windows.UI.Core.WindowActivatedEventArgs";
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct WindowSizeChangedEventArgs(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    WindowSizeChangedEventArgs,
    windows_core::IUnknown,
    windows_core::IInspectable
);
windows_core::imp::required_hierarchy!(WindowSizeChangedEventArgs, ICoreWindowEventArgs);
impl windows_core::RuntimeType for WindowSizeChangedEventArgs {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IWindowSizeChangedEventArgs>();
}
unsafe impl windows_core::Interface for WindowSizeChangedEventArgs {
    type Vtable = <IWindowSizeChangedEventArgs as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IWindowSizeChangedEventArgs as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl core::ops::Deref for WindowSizeChangedEventArgs {
    type Target = IWindowSizeChangedEventArgs;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
impl windows_core::RuntimeName for WindowSizeChangedEventArgs {
    const NAME: &'static str = "Windows.UI.Core.WindowSizeChangedEventArgs";
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct WindowingEnvironment(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    WindowingEnvironment,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl windows_core::RuntimeType for WindowingEnvironment {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IWindowingEnvironment>();
}
unsafe impl windows_core::Interface for WindowingEnvironment {
    type Vtable = <IWindowingEnvironment as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IWindowingEnvironment as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl core::ops::Deref for WindowingEnvironment {
    type Target = IWindowingEnvironment;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
impl windows_core::RuntimeName for WindowingEnvironment {
    const NAME: &'static str = "Windows.UI.WindowManagement.WindowingEnvironment";
}
unsafe impl Send for WindowingEnvironment {}
unsafe impl Sync for WindowingEnvironment {}
