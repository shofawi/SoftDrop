(() => {
  "use strict";

  const isTauri = Boolean(window.__TAURI__ && window.__TAURI__.core && window.__TAURI__.core.invoke);
  const tauriInvoke = (cmd, args) => window.__TAURI__.core.invoke(cmd, args);
  const tauriListen = (ev, cb) => window.__TAURI__.event.listen(ev, cb);

  const MAX_IMAGE_PREVIEW_BYTES = 30 * 1024 * 1024;
  const MAX_PDF_PREVIEW_BYTES = 50 * 1024 * 1024;
  const MAX_TEXT_PREVIEW_BYTES = 200 * 1024;

  const I18N = {
    en: {
      drop_overlay: "Drop files to share on this network",
      qr_scan_title: "Scan SoftDrop QR code",
      qr_scan_hint: "Point your camera at the QR code on the host screen",
      cancel: "Cancel",
      choose_mode: "Choose a mode",
      choose_mode_desc: "Start a host on this device or connect to another device on the same network.",
      start_host: "Start as Host",
      start_host_desc: "Run SoftDrop on this device and show a QR code for others to join.",
      scan_qr: "Scan QR code",
      scan_qr_desc: "Point your camera at the QR code on your computer to connect immediately.",
      connect_pin: "Connect with address and PIN",
      connect_pin_desc: "Join a laptop or phone by typing its address and 6-digit code.",
      host_addr_label: "Host address or QR link",
      pin_label: "6-digit PIN",
      pin_skip_hint: "(skip if pasting a QR pair link)",
      connect: "Connect",
      pair_this_device: "Pair this device",
      pair_gate_sub: "Enter the 6-digit PIN shown on the host device, or scan the QR code with your camera.",
      device_name: "Device name",
      optional: "(optional)",
      device_name_ph: "e.g. Pixel 8",
      pair_device: "Pair device",
      edit_profile: "Edit device profile",
      edit_profile_short: "Edit profile",
      settings: "Settings",
      language: "Language",
      status_connecting: "Connecting",
      status_connected: "Connected",
      status_reconnecting: "Reconnecting",
      pair_short: "Pair",
      pair_dialog_title: "Pair a device",
      switch_mode: "Switch mode",
      switch_theme: "Switch color theme",
      shared_files: "Shared files",
      apps: "Apps",
      choose_files: "Choose files",
      dropzone_title: "Drop files here or click to browse",
      dropzone_sub: "No size limit or compression. Paste an image with Ctrl+V to send a screenshot.",
      sort_newest: "Newest",
      sort_name: "Name",
      sort_size: "Size",
      sort_sender: "Sender",
      select: "Select",
      done: "Done",
      select_all: "Select all",
      clear_all: "Clear all",
      selected_count: "{n} selected",
      download: "Download",
      downloading: "Downloading...",
      downloading_badge: "Downloading",
      uploading_badge: "Uploading",
      sending_badge: "Sending",
      paused_badge: "Paused",
      resume: "Resume",
      discard: "Discard",
      remove: "Remove",
      preview: "Preview",
      files_empty_title: "No files shared yet.",
      files_empty_sub: "Pick files above or drop them anywhere in this window to send them over Wi-Fi.",
      shared_clipboard: "Shared clipboard",
      clip_placeholder: "Paste a link, code snippet, or note...",
      ctrl_enter_send: "Ctrl+Enter to send",
      send_note: "Send note",
      clips_empty_title: "Clipboard is empty.",
      clips_empty_sub: "Send a link or short note above to copy it from another device.",
      tab_files: "Files",
      tab_clipboard: "Clipboard",
      new_code: "New code",
      close: "Close",
      pair_instruction: "Scan this code on the same Wi-Fi network.",
      address: "Address",
      copy: "Copy",
      copied: "Copied",
      paired_devices: "Paired devices",
      connect_another: "Connect to another SoftDrop",
      open: "Open",
      device_profile: "This device",
      this_device: "This device",
      choose_photo: "Choose photo",
      remove_photo: "Remove photo",
      save: "Save",
      save_location: "Save location",
      ask_every_time: "Ask where to save every time",
      ask_every_time_hint_android: "Pick Internal storage or SD card each time you download.",
      ask_every_time_hint_desktop: "Choose a destination folder each time you save a file.",
      choose_default_folder: "Choose default folder",
      change_default_folder: "Change default folder",
      change_save_folder: "Change save folder",
      reset: "Reset",
      sdcard_hint: "Pick any folder in Internal storage or on your SD card. You can also choose SD card files when uploading.",
      transfer_tuning: "Transfer tuning",
      advanced_tag: "(advanced)",
      preset_auto: "Auto",
      preset_stable: "Stable",
      preset_fast: "Fast LAN",
      cfg_chunk_label: "Upload chunk size",
      cfg_parallel_label: "Parallel upload chunks",
      cfg_retries_label: "Retries on Wi-Fi drop",
      cfg_dl_parallel_label: "Simultaneous downloads",
      connection_info: "Connection info",
      version: "Version",
      about_heading: "About",
      about_credit: "Made by shofawi",
      about_desc: "Send files and clipboard notes over local Wi-Fi. Install it on one device, and anyone else on the same network can join from a browser or QR code.",
      switch_mode_title: "Switch mode?",
      switch_mode_desc: "Switching mode disconnects this session and returns to the Host or Client chooser. Files already saved stay intact.",
      switch_mode_warn: "A transfer is currently running. Switching mode now will cancel active uploads or downloads.",
      stay_here: "Stay here",
      cancel_and_switch: "Cancel transfers & switch",
      send_installed_apps: "Send installed apps",
      search_apps_ph: "Search installed apps...",
      show_system_apps: "Show system apps",
      loading_apps: "Loading installed apps...",
      select_apps_hint: "Tap apps to select",
      send_selected: "Send selected",
      no_apps_match: "No apps match your search.",
      no_apps_found: "No shareable apps found.",
      file_preview: "File preview",
      all_senders: "All ({n})",
      from_sender: "From {name}",
      downloaded_by: "Downloaded by {names}",
      you_suffix: "{name} (you)",
      just_now: "just now",
      secs_ago: "{n}s ago",
      mins_ago: "{n}m ago",
      ram_safe: "Estimated RAM buffer: ~{mb} MB (safe for mobile & Wi-Fi).",
      ram_warn: "Estimated RAM buffer: ~{mb} MB. Lower chunk size or streams on phones with limited RAM.",
      toast_copied: "Copied to clipboard",
      toast_copy_fail: "Could not copy automatically. Select and copy the text.",
      toast_profile_saved: "Device profile updated",
      toast_photo_err: "Could not read that image. Try another photo.",
      toast_file_removed: "File removed",
      toast_files_removed: "{n} files removed",
      toast_note_removed: "Note removed",
      toast_device_removed: "Device removed",
      toast_host_ready: "Host ready. Tap the QR button to pair another device.",
      toast_new_code: "Generated new QR code and PIN",
      toast_nets_refreshed: "Networks refreshed",
      toast_dl_cancelled: "Download cancelled",
      toast_saved_file: "Saved {path} ({size})",
      toast_sent_file: "Sent {name}",
      toast_sent_files: "Sent {n} files",
      toast_cancelled: "Cancelled {name}",
      toast_cancelled_by_host: "{name} was cancelled by host",
      toast_preset: "Transfer preset: {name}",
      toast_preparing_one: "Preparing app...",
      toast_preparing_many: "Preparing {n} apps to send...",
      toast_batch_tip: "Tip: Choose a default folder in Settings for one-tap batch downloads.",
      net_off_desc: "Wi-Fi and Hotspot are both off. Turn one on to share files nearby.",
      open_wifi: "Turn on Wi-Fi",
      open_hotspot: "Hotspot",
      nearby_hosts: "Nearby on this Wi-Fi",
      scan_again: "Scan",
      scanning: "Scanning...",
      no_nearby_hosts: "No other SoftDrop host found on this Wi-Fi.",
      folder_btn: "Folder",
      packing_folder: "Packing folder into ZIP...",
      search_files_ph: "Search shared files...",
      clear_all_files: "Clear",
      clear_files_title: "Clear all shared files?",
      clear_files_desc: "This removes every file from this SoftDrop session. Files you already downloaded stay saved on your device.",
      clear_files_confirm: "Clear all",
      toast_files_cleared: "All shared files cleared",
      no_files_match: "No files match your search.",
      qr_offline_hint: "Turn on Wi-Fi or Hotspot to generate a scannable QR",
      auto_download: "Auto-download incoming files",
      auto_download_hint: "Automatically save new files sent by other devices to your default folder.",
      toast_auto_dl_on: "Auto-download enabled",
      toast_auto_dl_off: "Auto-download turned off",
      toast_auto_dl_need_folder: "Choose a default folder and turn off 'Ask every time' for automatic downloads.",
      toast_share_queued: "Shared items ready — choose Host or Client to send them.",
      toast_share_sent_note: "Shared text added to clipboard",
      toast_share_sending: "Sending {n} shared item(s)...",
      mode_host: "Host",
      mode_client: "Client",
    },
    id: {
      drop_overlay: "Lepaskan file untuk dibagikan di jaringan ini",
      qr_scan_title: "Pindai kode QR SoftDrop",
      qr_scan_hint: "Arahkan kamera ke kode QR di layar perangkat host",
      cancel: "Batal",
      choose_mode: "Pilih mode",
      choose_mode_desc: "Jalankan host di perangkat ini atau sambungkan ke perangkat lain di Wi-Fi yang sama.",
      start_host: "Mulai sebagai Host",
      start_host_desc: "Jalankan SoftDrop di perangkat ini dan tampilkan kode QR agar perangkat lain bisa bergabung.",
      scan_qr: "Pindai kode QR",
      scan_qr_desc: "Arahkan kamera ke kode QR di komputer untuk langsung terhubung.",
      connect_pin: "Hubungkan dengan alamat & PIN",
      connect_pin_desc: "Gabung ke laptop atau HP dengan memasukkan alamat dan PIN 6 digit.",
      host_addr_label: "Alamat host atau tautan QR",
      pin_label: "PIN 6 digit",
      pin_skip_hint: "(kosongkan jika menempel tautan QR)",
      connect: "Hubungkan",
      pair_this_device: "Pasangkan perangkat ini",
      pair_gate_sub: "Masukkan PIN 6 digit yang tampil di perangkat host, atau pindai kode QR dengan kamera.",
      device_name: "Nama perangkat",
      optional: "(opsional)",
      device_name_ph: "mis. HP Shofia",
      pair_device: "Pasangkan perangkat",
      edit_profile: "Ubah profil perangkat",
      edit_profile_short: "Ubah profil",
      settings: "Pengaturan",
      language: "Bahasa",
      status_connecting: "Menghubungkan",
      status_connected: "Terhubung",
      status_reconnecting: "Menyambung ulang",
      pair_short: "Hubungkan",
      pair_dialog_title: "Hubungkan perangkat",
      switch_mode: "Ganti mode",
      switch_theme: "Ganti tema warna",
      shared_files: "File bersama",
      apps: "Aplikasi",
      choose_files: "Pilih file",
      dropzone_title: "Seret file ke sini atau klik untuk memilih",
      dropzone_sub: "Tanpa batas ukuran atau kompresi. Tempel gambar dengan Ctrl+V untuk kirim tangkapan layar.",
      sort_newest: "Terbaru",
      sort_name: "Nama",
      sort_size: "Ukuran",
      sort_sender: "Pengirim",
      select: "Pilih",
      done: "Selesai",
      select_all: "Pilih semua",
      clear_all: "Batal pilih",
      selected_count: "{n} dipilih",
      download: "Unduh",
      downloading: "Mengunduh...",
      downloading_badge: "Mengunduh",
      uploading_badge: "Mengunggah",
      sending_badge: "Mengirim",
      paused_badge: "Dijeda",
      resume: "Lanjutkan",
      discard: "Hapus",
      remove: "Hapus",
      preview: "Pratinjau",
      files_empty_title: "Belum ada file yang dibagikan.",
      files_empty_sub: "Pilih file di atas atau seret ke jendela ini untuk mengirim lewat Wi-Fi.",
      shared_clipboard: "Papan klip bersama",
      clip_placeholder: "Tempel tautan, potongan kode, atau catatan...",
      ctrl_enter_send: "Ctrl+Enter untuk kirim",
      send_note: "Kirim catatan",
      clips_empty_title: "Papan klip masih kosong.",
      clips_empty_sub: "Kirim tautan atau catatan singkat di atas agar bisa disalin dari perangkat lain.",
      tab_files: "File",
      tab_clipboard: "Papan Klip",
      new_code: "Kode baru",
      close: "Tutup",
      pair_instruction: "Pindai kode ini dari jaringan Wi-Fi yang sama.",
      address: "Alamat",
      copy: "Salin",
      copied: "Tersalin",
      paired_devices: "Perangkat terhubung",
      connect_another: "Hubungkan ke SoftDrop lain",
      open: "Buka",
      device_profile: "Perangkat ini",
      this_device: "Perangkat ini",
      choose_photo: "Pilih foto",
      remove_photo: "Hapus foto",
      save: "Simpan",
      save_location: "Lokasi simpan",
      ask_every_time: "Tanya lokasi simpan tiap kali unduh",
      ask_every_time_hint_android: "Pilih penyimpanan Internal atau kartu SD setiap kali mengunduh.",
      ask_every_time_hint_desktop: "Pilih folder tujuan setiap kali menyimpan file.",
      choose_default_folder: "Pilih folder default",
      change_default_folder: "Ubah folder default",
      change_save_folder: "Ubah folder simpan",
      reset: "Atur ulang",
      sdcard_hint: "Pilih folder di penyimpanan Internal atau kartu SD. Kamu juga bisa memilih file dari kartu SD saat mengunggah.",
      transfer_tuning: "Setelan transfer",
      advanced_tag: "(lanjutan)",
      preset_auto: "Otomatis",
      preset_stable: "Stabil",
      preset_fast: "LAN Cepat",
      cfg_chunk_label: "Ukuran potongan unggah",
      cfg_parallel_label: "Jalur unggah paralel",
      cfg_retries_label: "Coba ulang saat Wi-Fi putus",
      cfg_dl_parallel_label: "Unduhan bersamaan",
      connection_info: "Info koneksi",
      version: "Versi",
      about_heading: "Tentang",
      about_credit: "Dibuat oleh shofawi",
      about_desc: "Kirim file dan papan klip lewat Wi-Fi lokal. Cukup pasang di satu perangkat, perangkat lain tinggal buka lewat browser atau pindai QR.",
      switch_mode_title: "Ganti mode?",
      switch_mode_desc: "Mengganti mode akan memutus sesi ini dan kembali ke pilihan Host atau Client. File yang sudah tersimpan tetap aman.",
      switch_mode_warn: "Ada transfer yang sedang berjalan. Mengganti mode sekarang akan membatalkan unggahan atau unduhan aktif.",
      stay_here: "Tetap di sini",
      cancel_and_switch: "Batalkan transfer & ganti",
      send_installed_apps: "Kirim aplikasi terpasang",
      search_apps_ph: "Cari aplikasi terpasang...",
      show_system_apps: "Tampilkan aplikasi sistem",
      loading_apps: "Memuat daftar aplikasi...",
      select_apps_hint: "Ketuk aplikasi untuk memilih",
      send_selected: "Kirim pilihan",
      no_apps_match: "Tidak ada aplikasi yang cocok.",
      no_apps_found: "Tidak ada aplikasi yang bisa dibagikan.",
      file_preview: "Pratinjau file",
      all_senders: "Semua ({n})",
      from_sender: "Dari {name}",
      downloaded_by: "Diunduh oleh {names}",
      you_suffix: "{name} (kamu)",
      just_now: "baru saja",
      secs_ago: "{n} dtk lalu",
      mins_ago: "{n} mnt lalu",
      ram_safe: "Perkiraan buffer RAM: ~{mb} MB (aman untuk HP & Wi-Fi).",
      ram_warn: "Perkiraan buffer RAM: ~{mb} MB. Turunkan ukuran potongan atau jalur jika RAM HP terbatas.",
      toast_copied: "Disalin ke papan klip",
      toast_copy_fail: "Gagal menyalin otomatis. Pilih dan salin teks secara manual.",
      toast_profile_saved: "Profil perangkat diperbarui",
      toast_photo_err: "Gambar tidak bisa dibaca. Coba foto lain.",
      toast_file_removed: "File dihapus",
      toast_files_removed: "{n} file dihapus",
      toast_note_removed: "Catatan dihapus",
      toast_device_removed: "Perangkat dikeluarkan",
      toast_host_ready: "Host siap. Ketuk tombol QR untuk menghubungkan perangkat lain.",
      toast_new_code: "Kode QR dan PIN baru dibuat",
      toast_nets_refreshed: "Daftar jaringan diperbarui",
      toast_dl_cancelled: "Unduhan dibatalkan",
      toast_saved_file: "Tersimpan di {path} ({size})",
      toast_sent_file: "{name} terkirim",
      toast_sent_files: "{n} file terkirim",
      toast_cancelled: "{name} dibatalkan",
      toast_cancelled_by_host: "{name} dibatalkan oleh host",
      toast_preset: "Preset transfer: {name}",
      toast_preparing_one: "Menyiapkan aplikasi...",
      toast_preparing_many: "Menyiapkan {n} aplikasi untuk dikirim...",
      toast_batch_tip: "Tips: Pilih folder default di Pengaturan agar unduh massal cukup sekali ketuk.",
      net_off_desc: "Wi-Fi dan Hotspot masih mati. Nyalakan salah satu untuk mulai berbagi.",
      open_wifi: "Nyalakan Wi-Fi",
      open_hotspot: "Hotspot",
      nearby_hosts: "Host di Wi-Fi ini",
      scan_again: "Pindai",
      scanning: "Memindai...",
      no_nearby_hosts: "Belum ada host SoftDrop lain di Wi-Fi ini.",
      folder_btn: "Folder",
      packing_folder: "Mengemas folder ke ZIP...",
      search_files_ph: "Cari file bersama...",
      clear_all_files: "Bersihkan",
      clear_files_title: "Bersihkan semua file bersama?",
      clear_files_desc: "Semua file di sesi SoftDrop ini akan dihapus. File yang sudah kamu unduh tetap aman di perangkatmu.",
      clear_files_confirm: "Bersihkan semua",
      toast_files_cleared: "Semua file bersama dibersihkan",
      no_files_match: "Tidak ada file yang cocok.",
      qr_offline_hint: "Nyalakan Wi-Fi atau Hotspot agar QR bisa dipindai",
      auto_download: "Unduh otomatis file masuk",
      auto_download_hint: "Simpan otomatis file baru dari perangkat lain ke folder default.",
      toast_auto_dl_on: "Unduh otomatis aktif",
      toast_auto_dl_off: "Unduh otomatis dimatikan",
      toast_auto_dl_need_folder: "Pilih folder default dan matikan 'Tanya lokasi simpan' agar unduh otomatis berjalan.",
      toast_share_queued: "File siap dikirim — pilih Host atau Client untuk melanjutkan.",
      toast_share_sent_note: "Teks yang dibagikan masuk ke papan klip",
      toast_share_sending: "Mengirim {n} item yang dibagikan...",
      mode_host: "Host",
      mode_client: "Client",
    },
  };

  function loadStoredLang() {
    try {
      const saved = localStorage.getItem("softdrop_lang");
      if (saved === "id" || saved === "en") return saved;
    } catch {
      // ignore
    }
    return "en";
  }

  function loadStoredProfile() {
    try {
      const name = localStorage.getItem("softdrop_device_name") || "";
      const avatar = localStorage.getItem("softdrop_avatar") || "";
      return {
        name: name.trim(),
        avatar: avatar.startsWith("data:image/") ? avatar : "",
      };
    } catch {
      return { name: "", avatar: "" };
    }
  }

  const TRANSFER_PRESETS = {
    auto: { preset: "auto", upload_chunk_mb: 0, upload_parallel: 4, max_retries: 6, download_parallel: 1 },
    stable: { preset: "stable", upload_chunk_mb: 1, upload_parallel: 2, max_retries: 10, download_parallel: 1 },
    fast: { preset: "fast", upload_chunk_mb: 4, upload_parallel: 6, max_retries: 6, download_parallel: 2 },
  };

  function loadStoredBrowserTransferConfig() {
    try {
      const raw = localStorage.getItem("softdrop_transfer_cfg");
      if (raw) {
        const p = JSON.parse(raw);
        return {
          preset: ["auto", "stable", "fast", "custom"].includes(p.preset) ? p.preset : "auto",
          upload_chunk_mb: [0, 1, 2, 4, 8].includes(Number(p.upload_chunk_mb)) ? Number(p.upload_chunk_mb) : 0,
          upload_parallel: Math.max(1, Math.min(6, Number(p.upload_parallel) || 4)),
          max_retries: Math.max(3, Math.min(10, Number(p.max_retries) || 6)),
          download_parallel: Math.max(1, Math.min(3, Number(p.download_parallel) || 1)),
        };
      }
    } catch {
      // ignore
    }
    return { ...TRANSFER_PRESETS.auto };
  }

  const state = {
    lang: loadStoredLang(),
    peer: null,
    hostName: "",
    connState: "connecting",
    draftAvatar: null,
    draftClearAvatar: false,
    nativeSettings: null,
    transferConfig: loadStoredBrowserTransferConfig(),
    mediaProxy: null,
    files: [],
    lastFilesSig: "",
    filterSender: "all",
    fileSearchQuery: "",
    sortBy: "newest",
    selectMode: false,
    selectedFileIds: new Set(),
    autoDownload: localStorage.getItem("softdrop_auto_download") === "1",
    nearbyHosts: [],
    nearbyScanning: false,
    processingShares: false,
    serverUploads: [],
    serverDownloads: [],
    activeUploadIds: new Set(),
    localUploadAborts: new Map(),
    activeDownloadFileIds: new Set(),
    activeTransfersCount: 0,
    nativeTransferRows: new Map(),
    installedApps: [],
    selectedAppPackages: new Set(),
    appUploadQueue: [],
    appUploadRunning: false,
    appsLoadedIncludeSystem: null,
    appsLoading: false,
    lastNotifMs: 0,
    clips: [],
    peers: [],
    pairInfo: null,
    selectedIp: sessionStorage.getItem("softdrop_selected_ip") || "",
    previewFile: null,
    previewReqId: 0,
    isScanning: false,
    ws: null,
    wsRetryMs: 1000,
    dragDepth: 0,
    lastScrollY: 0,
  };

  function t(key, vars) {
    const dict = I18N[state.lang] || I18N.en;
    let str = dict[key] !== undefined ? dict[key] : I18N.en[key] || key;
    if (vars) {
      for (const [k, v] of Object.entries(vars)) {
        str = str.replace(new RegExp(`\\{${k}\\}`, "g"), String(v));
      }
    }
    return str;
  }

  const els = {
    qrScannerOverlay: document.getElementById("qr-scanner-overlay"),
    qrCancelBtn: document.getElementById("qr-cancel-btn"),

    modeChooser: document.getElementById("mode-chooser"),
    modeAlert: document.getElementById("mode-alert"),
    modeNetBanner: document.getElementById("mode-net-banner"),
    modeOpenWifiBtn: document.getElementById("mode-open-wifi-btn"),
    modeOpenHotspotBtn: document.getElementById("mode-open-hotspot-btn"),
    startHostBtn: document.getElementById("start-host-btn"),
    scanQrBtn: document.getElementById("scan-qr-btn"),
    showClientBtn: document.getElementById("show-client-btn"),
    nativeClientForm: document.getElementById("native-client-form"),
    nativeHostInput: document.getElementById("native-host-input"),
    nativePinInput: document.getElementById("native-pin-input"),
    nativeConnectSubmit: document.getElementById("native-connect-submit"),
    nearbyHostsBlock: document.getElementById("nearby-hosts-block"),
    nearbyRefreshBtn: document.getElementById("nearby-refresh-btn"),
    nearbyHostsList: document.getElementById("nearby-hosts-list"),

    pairGate: document.getElementById("pair-gate"),
    pairGateAlert: document.getElementById("pair-gate-alert"),
    pinForm: document.getElementById("pin-form"),
    pinInput: document.getElementById("pin-input"),
    pinDeviceName: document.getElementById("pin-device-name"),
    pinSubmit: document.getElementById("pin-submit"),

    appShell: document.getElementById("app-shell"),
    brandMenuBtn: document.getElementById("brand-menu-btn"),
    brandMenu: document.getElementById("brand-menu"),
    menuProfileBtn: document.getElementById("menu-profile-btn"),
    menuProfileAvatar: document.getElementById("menu-profile-avatar"),
    menuProfileName: document.getElementById("menu-profile-name"),
    menuSettingsBtn: document.getElementById("menu-settings-btn"),
    langEnBtn: document.getElementById("lang-en-btn"),
    langIdBtn: document.getElementById("lang-id-btn"),

    connStatus: document.getElementById("conn-status"),
    connStatusText: document.getElementById("conn-status-text"),
    desktopPairBtn: document.getElementById("desktop-pair-btn"),
    topbarSwitchModeBtn: document.getElementById("topbar-switch-mode-btn"),
    topbarModeLabel: document.getElementById("topbar-mode-label"),

    themeToggle: document.getElementById("theme-toggle"),
    themeSun: document.getElementById("theme-icon-sun"),
    themeMoon: document.getElementById("theme-icon-moon"),
    themeMeta: document.getElementById("theme-color-meta"),

    workbench: document.getElementById("workbench"),
    mobileNav: document.getElementById("mobile-nav"),
    mobilePairFab: document.getElementById("mobile-pair-fab"),

    sendFolderBtn: document.getElementById("send-folder-btn"),
    sendAppsBtn: document.getElementById("send-apps-btn"),
    chooseFilesBtn: document.getElementById("choose-files-btn"),
    fileInput: document.getElementById("file-input"),
    dropzone: document.getElementById("dropzone"),
    dropOverlay: document.getElementById("drop-overlay"),
    uploadQueue: document.getElementById("upload-queue"),
    serverUploads: document.getElementById("server-uploads"),
    serverDownloads: document.getElementById("server-downloads"),
    filesSearchWrap: document.getElementById("files-search-wrap"),
    filesSearch: document.getElementById("files-search"),
    filesToolbar: document.getElementById("files-toolbar"),
    senderFilterBar: document.getElementById("sender-filter-bar"),
    filesSortBtn: document.getElementById("files-sort-btn"),
    filesSortLabel: document.getElementById("files-sort-label"),
    filesSortMenu: document.getElementById("files-sort-menu"),
    sortOptions: document.querySelectorAll(".sort-option"),
    filesSelectBtn: document.getElementById("files-select-btn"),
    filesClearAllBtn: document.getElementById("files-clear-all-btn"),
    selectionBar: document.getElementById("selection-bar"),
    selectionCount: document.getElementById("selection-count"),
    selectionSelectAll: document.getElementById("selection-select-all"),
    selectionDownloadBtn: document.getElementById("selection-download-btn"),
    selectionRemoveBtn: document.getElementById("selection-remove-btn"),
    selectionDoneBtn: document.getElementById("selection-done-btn"),
    filesCount: document.getElementById("files-count"),
    filesEmpty: document.getElementById("files-empty"),
    filesList: document.getElementById("files-list"),

    clipForm: document.getElementById("clip-form"),
    clipInput: document.getElementById("clip-input"),
    clipSubmit: document.getElementById("clip-submit"),
    clipsCount: document.getElementById("clips-count"),
    clipsEmpty: document.getElementById("clips-empty"),
    clipsList: document.getElementById("clips-list"),

    mobileTabs: document.querySelectorAll(".mobile-tab"),
    panes: document.querySelectorAll(".pane"),
    mobileFilesBadge: document.getElementById("mobile-files-badge"),
    mobileClipsBadge: document.getElementById("mobile-clips-badge"),

    pairDialog: document.getElementById("pair-dialog"),
    pairCloseBtn: document.getElementById("pair-close-btn"),
    pairNetBanner: document.getElementById("pair-net-banner"),
    pairOpenWifiBtn: document.getElementById("pair-open-wifi-btn"),
    pairOpenHotspotBtn: document.getElementById("pair-open-hotspot-btn"),
    qrFrame: document.getElementById("qr-frame"),
    qrOfflineOverlay: document.getElementById("qr-offline-overlay"),
    netPicker: document.getElementById("net-picker"),
    refreshNetsBtn: document.getElementById("refresh-nets-btn"),
    lanUrlText: document.getElementById("lan-url-text"),
    pairPinText: document.getElementById("pair-pin-text"),
    copyUrlBtn: document.getElementById("copy-url-btn"),
    copyPinBtn: document.getElementById("copy-pin-btn"),
    rotatePairBtn: document.getElementById("rotate-pair-btn"),
    peersCount: document.getElementById("peers-count"),
    peersList: document.getElementById("peers-list"),
    connectHostForm: document.getElementById("connect-host-form"),
    connectHostInput: document.getElementById("connect-host-input"),

    profileDialog: document.getElementById("profile-dialog"),
    profileCloseBtn: document.getElementById("profile-close-btn"),
    profileForm: document.getElementById("profile-form"),
    profileAvatarPreview: document.getElementById("profile-avatar-preview"),
    profilePickPhotoBtn: document.getElementById("profile-pick-photo-btn"),
    profileRemovePhotoBtn: document.getElementById("profile-remove-photo-btn"),
    profilePhotoInput: document.getElementById("profile-photo-input"),
    profileNameInput: document.getElementById("profile-name-input"),
    profileCancelBtn: document.getElementById("profile-cancel-btn"),
    profileSaveBtn: document.getElementById("profile-save-btn"),

    settingsDialog: document.getElementById("settings-dialog"),
    settingsCloseBtn: document.getElementById("settings-close-btn"),
    settingsSavePath: document.getElementById("settings-save-path"),
    storageVolumes: document.getElementById("storage-volumes"),
    askEveryTimeRow: document.getElementById("ask-every-time-row"),
    askEveryTimeToggle: document.getElementById("ask-every-time-toggle"),
    askEveryTimeHint: document.getElementById("ask-every-time-hint"),
    autoDownloadToggle: document.getElementById("auto-download-toggle"),
    changeFolderBtn: document.getElementById("change-folder-btn"),
    resetFolderBtn: document.getElementById("reset-folder-btn"),
    sdcardUploadHint: document.getElementById("sdcard-upload-hint"),
    settingsDeviceName: document.getElementById("settings-device-name"),
    settingsRenameBtn: document.getElementById("settings-rename-btn"),
    presetBtns: document.querySelectorAll(".preset-btn"),
    segBtns: document.querySelectorAll(".seg-btn"),
    cfgRamNote: document.getElementById("cfg-ram-note"),
    diagVersion: document.getElementById("diag-version"),
    aboutVersion: document.getElementById("about-version"),
    aboutGithubLink: document.getElementById("about-github-link"),
    diagPlatform: document.getElementById("diag-platform"),
    diagMode: document.getElementById("diag-mode"),
    diagTarget: document.getElementById("diag-target"),

    clearFilesDialog: document.getElementById("clear-files-dialog"),
    clearFilesCloseBtn: document.getElementById("clear-files-close-btn"),
    clearFilesCancelBtn: document.getElementById("clear-files-cancel-btn"),
    clearFilesConfirmBtn: document.getElementById("clear-files-confirm-btn"),

    switchModeDialog: document.getElementById("switch-mode-dialog"),
    switchModeCloseBtn: document.getElementById("switch-mode-close-btn"),
    switchModeDesc: document.getElementById("switch-mode-desc"),
    switchModeActiveWarn: document.getElementById("switch-mode-active-warn"),
    switchModeCancelBtn: document.getElementById("switch-mode-cancel-btn"),
    switchModeConfirmBtn: document.getElementById("switch-mode-confirm-btn"),

    appsDialog: document.getElementById("apps-dialog"),
    appsCloseBtn: document.getElementById("apps-close-btn"),
    appsSearch: document.getElementById("apps-search"),
    appsShowSystem: document.getElementById("apps-show-system"),
    appsStatus: document.getElementById("apps-status"),
    appsList: document.getElementById("apps-list"),
    appsSelectedLabel: document.getElementById("apps-selected-label"),
    appsSendSelectedBtn: document.getElementById("apps-send-selected-btn"),

    previewDialog: document.getElementById("preview-dialog"),
    previewTitle: document.getElementById("preview-title"),
    previewSub: document.getElementById("preview-sub"),
    previewDownload: document.getElementById("preview-download"),
    previewClose: document.getElementById("preview-close"),
    previewBody: document.getElementById("preview-body"),

    toastRegion: document.getElementById("toast-region"),
  };

  function applyLanguage(lang) {
    state.lang = lang === "id" ? "id" : "en";
    try {
      localStorage.setItem("softdrop_lang", state.lang);
    } catch {
      // ignore
    }
    document.documentElement.lang = state.lang;

    document.querySelectorAll("[data-i18n]").forEach((el) => {
      const key = el.getAttribute("data-i18n");
      if (key) el.textContent = t(key);
    });
    document.querySelectorAll("[data-i18n-placeholder]").forEach((el) => {
      const key = el.getAttribute("data-i18n-placeholder");
      if (key) el.setAttribute("placeholder", t(key));
    });
    document.querySelectorAll("[data-i18n-title]").forEach((el) => {
      const key = el.getAttribute("data-i18n-title");
      if (key) {
        el.setAttribute("title", t(key));
        el.setAttribute("aria-label", t(key));
      }
    });

    if (els.langEnBtn) els.langEnBtn.classList.toggle("is-selected", state.lang === "en");
    if (els.langIdBtn) els.langIdBtn.classList.toggle("is-selected", state.lang === "id");

    updateSortUi();
    renderTransferConfigUi();
    setConnStatus(state.connState);
    if (state.nativeSettings) renderNativeSettings(state.nativeSettings);
    if (state.peer) {
      updateSelfProfileUi();
      renderFiles(true);
      renderServerUploads();
      renderServerDownloads();
      renderClips();
      renderPeers();
      if (els.appsDialog?.open) renderInstalledApps();
    }
  }

  function avatarInitial(name) {
    const clean = String(name || "").trim();
    return clean ? clean.charAt(0).toUpperCase() : "D";
  }

  function isSafeAvatarUrl(url) {
    return (
      typeof url === "string" &&
      (url.startsWith("data:image/jpeg;base64,") ||
        url.startsWith("data:image/png;base64,") ||
        url.startsWith("data:image/webp;base64,"))
    );
  }

  function renderAvatarInto(el, name, avatarUrl) {
    if (!el) return;
    if (isSafeAvatarUrl(avatarUrl)) {
      const img = document.createElement("img");
      img.src = avatarUrl;
      img.alt = "";
      el.replaceChildren(img);
    } else {
      el.textContent = avatarInitial(name);
    }
  }

  function createAvatarNode(name, avatarUrl, sizeClass = "avatar-xs") {
    const span = document.createElement("span");
    span.className = `avatar-circle ${sizeClass}`;
    span.setAttribute("aria-hidden", "true");
    renderAvatarInto(span, name, avatarUrl);
    return span;
  }

  function findPeerAvatarByName(senderName) {
    if (!senderName) return "";
    if (state.peer && state.peer.name === senderName && isSafeAvatarUrl(state.peer.avatar)) {
      return state.peer.avatar;
    }
    const found = state.peers.find((p) => p.name === senderName && isSafeAvatarUrl(p.avatar));
    return found ? found.avatar : "";
  }

  function updateSelfProfileUi() {
    const name = state.peer?.name || t("this_device");
    const avatar = state.peer?.avatar || "";
    if (els.menuProfileName) els.menuProfileName.textContent = name;
    if (els.menuProfileAvatar) renderAvatarInto(els.menuProfileAvatar, name, avatar);
    if (els.settingsDeviceName) els.settingsDeviceName.textContent = name;
  }

  function resizeAvatarFile(file) {
    return new Promise((resolve, reject) => {
      const reader = new FileReader();
      reader.onerror = () => reject(new Error(t("toast_photo_err")));
      reader.onload = () => {
        const img = new Image();
        img.onerror = () => reject(new Error(t("toast_photo_err")));
        img.onload = () => {
          const size = 96;
          const canvas = document.createElement("canvas");
          canvas.width = size;
          canvas.height = size;
          const ctx = canvas.getContext("2d");
          if (!ctx) {
            reject(new Error(t("toast_photo_err")));
            return;
          }
          const side = Math.min(img.width, img.height);
          const sx = Math.max(0, Math.floor((img.width - side) / 2));
          const sy = Math.max(0, Math.floor((img.height - side) / 2));
          ctx.drawImage(img, sx, sy, side, side, 0, 0, size, size);

          let dataUrl = canvas.toDataURL("image/jpeg", 0.82);
          if (dataUrl.length > 30000) {
            dataUrl = canvas.toDataURL("image/jpeg", 0.65);
          }
          resolve(dataUrl);
        };
        img.src = String(reader.result || "");
      };
      reader.readAsDataURL(file);
    });
  }

  function openProfileDialog() {
    if (!state.peer || !els.profileDialog) return;
    state.draftAvatar = isSafeAvatarUrl(state.peer.avatar) ? state.peer.avatar : "";
    state.draftClearAvatar = false;
    if (els.profileNameInput) els.profileNameInput.value = state.peer.name || "";
    renderAvatarInto(els.profileAvatarPreview, state.peer.name, state.draftAvatar);
    if (els.profileRemovePhotoBtn) els.profileRemovePhotoBtn.hidden = !state.draftAvatar;
    els.profileDialog.showModal();
  }

  function setSortMenuOpen(open) {
    if (!els.filesSortMenu || !els.filesSortBtn) return;
    els.filesSortMenu.hidden = !open;
    els.filesSortBtn.setAttribute("aria-expanded", open ? "true" : "false");
  }

  function updateSortUi() {
    const labelMap = {
      newest: "sort_newest",
      name: "sort_name",
      size: "sort_size",
      sender: "sort_sender",
    };
    const key = labelMap[state.sortBy] || "sort_newest";
    if (els.filesSortLabel) els.filesSortLabel.textContent = t(key);
    if (els.sortOptions) {
      els.sortOptions.forEach((btn) => {
        const active = btn.dataset.sort === state.sortBy;
        btn.classList.toggle("is-selected", active);
        btn.setAttribute("aria-checked", active ? "true" : "false");
      });
    }
  }

  function setPairFabTucked(tucked) {
    if (!els.mobilePairFab) return;
    els.mobilePairFab.classList.toggle("is-tucked", Boolean(tucked));
  }

  function setMobileNavKbHidden(hidden) {
    if (!els.mobileNav) return;
    els.mobileNav.classList.toggle("is-kb-hidden", Boolean(hidden));
  }

  function setActiveMobileTab(targetId, scrollWorkbench = true) {
    els.mobileTabs.forEach((tab) => {
      tab.classList.toggle("is-active", tab.dataset.target === targetId);
    });
    els.panes.forEach((p) => {
      p.classList.toggle("is-active", p.id === targetId);
    });
    setPairFabTucked(false);
    if (scrollWorkbench && els.workbench && window.innerWidth < 920) {
      const idx = targetId === "tab-clipboard" ? 1 : 0;
      els.workbench.scrollTo({
        left: idx * els.workbench.clientWidth,
        behavior: "smooth",
      });
    }
  }

  function checkAndroidNetworkBanner() {
    const bridge = getAndroidBridge();
    if (!bridge || typeof bridge.getNetworkStatusJson !== "function") {
      if (els.modeNetBanner) els.modeNetBanner.hidden = true;
      if (els.pairNetBanner) els.pairNetBanner.hidden = true;
      return { wifiEnabled: true, hasLanIp: true };
    }
    let status = { wifiEnabled: true, hasLanIp: true };
    try {
      const parsed = JSON.parse(bridge.getNetworkStatusJson());
      status = {
        wifiEnabled: Boolean(parsed.wifiEnabled),
        hasLanIp: Boolean(parsed.hasLanIp),
      };
    } catch {
      // ignore
    }
    const offline = !status.wifiEnabled && !status.hasLanIp;
    if (els.modeNetBanner) els.modeNetBanner.hidden = !offline;
    if (els.pairNetBanner) {
      const onlyLoopback =
        state.pairInfo &&
        Array.isArray(state.pairInfo.interfaces) &&
        state.pairInfo.interfaces.every((i) => i.ip === "127.0.0.1");
      els.pairNetBanner.hidden = !(offline || onlyLoopback);
    }
    return status;
  }

  function openPairDialog() {
    if (!els.pairDialog) return;
    checkAndroidNetworkBanner();
    els.pairDialog.showModal();
    apiJson(pairInfoUrl("/api/pair-info"))
      .then((info) => {
        state.pairInfo = info;
        if (info?.selected_ip) state.selectedIp = info.selected_ip;
        renderPairInfo();
        checkAndroidNetworkBanner();
      })
      .catch(() => {});
  }

  function initTheme() {
    const saved = localStorage.getItem("softdrop_theme");
    const prefersDark = window.matchMedia("(prefers-color-scheme: dark)").matches;
    applyTheme(saved || (prefersDark ? "dark" : "light"));

    els.themeToggle.addEventListener("click", () => {
      const next = document.documentElement.dataset.theme === "dark" ? "light" : "dark";
      localStorage.setItem("softdrop_theme", next);
      applyTheme(next);
    });
  }

  function applyTheme(theme) {
    document.documentElement.dataset.theme = theme;
    els.themeSun.toggleAttribute("hidden", theme !== "dark");
    els.themeMoon.toggleAttribute("hidden", theme === "dark");
    els.themeMeta.setAttribute("content", theme === "dark" ? "#111418" : "#F4F5F7");
  }

  function showToast(message, kind = "info") {
    const el = document.createElement("div");
    el.className = "toast";
    el.dataset.kind = kind;
    el.textContent = message;
    els.toastRegion.appendChild(el);
    setTimeout(() => el.remove(), 2800);
  }

  function setBrandMenuOpen(open) {
    if (!els.brandMenu || !els.brandMenuBtn) return;
    els.brandMenu.hidden = !open;
    els.brandMenuBtn.setAttribute("aria-expanded", open ? "true" : "false");
  }

  function closeAllDialogs() {
    setSortMenuOpen(false);
    for (const dlg of [
      els.pairDialog,
      els.profileDialog,
      els.settingsDialog,
      els.clearFilesDialog,
      els.switchModeDialog,
      els.appsDialog,
      els.previewDialog,
    ]) {
      if (dlg && dlg.open) dlg.close();
    }
  }

  function clearNativeTransferRows() {
    for (const entry of state.nativeTransferRows.values()) {
      entry.row.remove();
    }
    state.nativeTransferRows.clear();
    state.activeUploadIds.clear();
    state.activeTransfersCount = 0;
    if (els.uploadQueue.children.length === 0) {
      els.uploadQueue.hidden = true;
    }
  }

  async function copyText(text, buttonEl) {
    let copied = false;
    if (navigator.clipboard && window.isSecureContext) {
      try {
        await navigator.clipboard.writeText(text);
        copied = true;
      } catch {
        copied = false;
      }
    }
    if (!copied) {
      const ta = document.createElement("textarea");
      ta.value = text;
      ta.setAttribute("readonly", "");
      ta.style.position = "fixed";
      ta.style.opacity = "0";
      document.body.appendChild(ta);
      ta.select();
      ta.setSelectionRange(0, text.length);
      try {
        copied = document.execCommand("copy");
      } catch {
        copied = false;
      }
      ta.remove();
    }

    if (!copied) {
      showToast(t("toast_copy_fail"), "error");
      return;
    }

    if (buttonEl) {
      const original = buttonEl.textContent;
      buttonEl.textContent = t("copied");
      setTimeout(() => {
        buttonEl.textContent = original;
      }, 1500);
    } else {
      showToast(t("toast_copied"));
    }
  }

  function formatBytes(bytes) {
    if (bytes < 1024) return `${bytes} B`;
    const units = ["KB", "MB", "GB", "TB"];
    let val = bytes / 1024;
    let idx = 0;
    while (val >= 1024 && idx < units.length - 1) {
      val /= 1024;
      idx += 1;
    }
    return `${val >= 100 ? val.toFixed(0) : val.toFixed(1)} ${units[idx]}`;
  }

  function formatTime(ms) {
    const diff = Math.max(0, Math.floor((Date.now() - ms) / 1000));
    if (diff < 10) return t("just_now");
    if (diff < 60) return t("secs_ago", { n: diff });
    if (diff < 3600) return t("mins_ago", { n: Math.floor(diff / 60) });
    return new Date(ms).toLocaleTimeString([], { hour: "2-digit", minute: "2-digit" });
  }

  function formatPin(pin) {
    const digits = String(pin || "").replace(/\D/g, "").slice(0, 6);
    if (digits.length <= 3) return digits;
    return `${digits.slice(0, 3)} ${digits.slice(3)}`;
  }

  function canPreview(mime) {
    return (
      mime === "image/png" ||
      mime === "image/jpeg" ||
      mime === "image/webp" ||
      mime === "image/gif" ||
      mime === "image/avif" ||
      mime === "application/pdf" ||
      mime === "text/plain" ||
      mime.startsWith("audio/") ||
      mime.startsWith("video/")
    );
  }

  function createFileTypeSvg(mime) {
    const svg = document.createElementNS("http://www.w3.org/2000/svg", "svg");
    svg.setAttribute("viewBox", "0 0 24 24");
    svg.setAttribute("fill", "none");
    svg.setAttribute("stroke", "currentColor");
    svg.setAttribute("stroke-width", "1.75");
    svg.setAttribute("stroke-linecap", "round");
    svg.setAttribute("stroke-linejoin", "round");
    svg.setAttribute("aria-hidden", "true");
    svg.classList.add("icon");

    const add = (tag, attrs) => {
      const node = document.createElementNS("http://www.w3.org/2000/svg", tag);
      for (const [k, v] of Object.entries(attrs)) node.setAttribute(k, v);
      svg.appendChild(node);
    };

    if (mime.startsWith("image/")) {
      add("rect", { x: "3", y: "3", width: "18", height: "18", rx: "2" });
      add("circle", { cx: "8.5", cy: "8.5", r: "1.5" });
      add("path", { d: "M21 15l-5-5L5 21" });
    } else if (mime.startsWith("video/")) {
      add("rect", { x: "2", y: "5", width: "15", height: "14", rx: "2" });
      add("path", { d: "M17 10l5-3v10l-5-3z" });
    } else if (mime.startsWith("audio/")) {
      add("path", { d: "M9 18V5l12-2v13" });
      add("circle", { cx: "6", cy: "18", r: "3" });
      add("circle", { cx: "18", cy: "16", r: "3" });
    } else {
      add("path", { d: "M14 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8z" });
      add("polyline", { points: "14 2 14 8 20 8" });
    }
    return svg;
  }

  function getAndroidBridge() {
    return window.SoftDropAndroid || null;
  }

  function getAndroidSavedFolder() {
    const bridge = getAndroidBridge();
    if (!bridge || typeof bridge.getSavedFolderJson !== "function") {
      return { uri: "", label: "" };
    }
    try {
      const parsed = JSON.parse(bridge.getSavedFolderJson());
      return {
        uri: typeof parsed.uri === "string" ? parsed.uri : "",
        label: typeof parsed.label === "string" ? parsed.label : "",
      };
    } catch {
      return { uri: "", label: "" };
    }
  }

  function syncAndroidTransferService(title, detail, percent, force = false) {
    const bridge = getAndroidBridge();
    if (!bridge || typeof bridge.updateTransferNotification !== "function") return;
    const count = state.activeTransfersCount;
    const now = Date.now();
    if (!force && count > 0 && now - state.lastNotifMs < 400) return;
    state.lastNotifMs = now;
    try {
      bridge.updateTransferNotification(
        count,
        title || "SoftDrop transfer",
        detail || "",
        typeof percent === "number" ? percent : -1
      );
    } catch {
      // ignore bridge errors
    }
  }

  function syncAndroidHostKeepAlive(active) {
    const bridge = getAndroidBridge();
    if (!bridge || typeof bridge.setHostKeepAlive !== "function") return;
    try {
      const subtitle = state.pairInfo?.lan_url
        ? `Sharing on ${state.pairInfo.lan_url}`
        : "SoftDrop host is running on Wi-Fi";
      bridge.setHostKeepAlive(Boolean(active), subtitle);
    } catch {
      // ignore bridge errors
    }
  }

  async function downloadNativeFile(file, triggerBtn) {
    if (!file) return;
    const prevLabel = triggerBtn ? triggerBtn.textContent : "";
    if (triggerBtn) {
      triggerBtn.disabled = true;
      triggerBtn.textContent = "Downloading...";
    }

    state.activeDownloadFileIds.add(file.id);
    renderServerDownloads();

    let destUri = null;
    let destLabel = null;
    const bridge = getAndroidBridge();
    if (
      bridge &&
      typeof bridge.createFileInSavedFolder === "function" &&
      !state.nativeSettings?.ask_every_time
    ) {
      const saf = getAndroidSavedFolder();
      if (saf.uri) {
        try {
          const createdUri = bridge.createFileInSavedFolder(
            file.name,
            file.mime || "application/octet-stream"
          );
          if (createdUri) {
            destUri = createdUri;
            destLabel = `${saf.label} / ${file.name}`;
          }
        } catch {
          destUri = null;
        }
      }
    }

    if (bridge && typeof bridge.updateTransferNotification === "function") {
      try {
        bridge.updateTransferNotification(
          Math.max(1, state.activeTransfersCount + 1),
          `Downloading ${file.name}`,
          "Starting download...",
          -1
        );
      } catch {
        // ignore
      }
    }

    try {
      const res = await tauriInvoke("native_download_file", {
        fileId: file.id,
        fileName: file.name,
        fileSize: file.size || null,
        destUri,
        destLabel,
      });
      if (res && res.cancelled) {
        showToast(t("toast_dl_cancelled"));
      } else if (res) {
        const savedPath = res.path || file.name;
        showToast(t("toast_saved_file", { path: savedPath, size: formatBytes(res.size) }));
      }
    } catch (err) {
      showToast(String(err), "error");
    } finally {
      state.activeDownloadFileIds.delete(file.id);
      renderServerDownloads();
      syncAndroidTransferService("", "", -2, true);
      if (triggerBtn) {
        triggerBtn.disabled = false;
        triggerBtn.textContent = prevLabel || t("download");
      }
    }
  }

  async function loadMediaProxy() {
    if (!isTauri) return null;
    if (state.mediaProxy) return state.mediaProxy;
    try {
      state.mediaProxy = await tauriInvoke("native_get_media_proxy");
      return state.mediaProxy;
    } catch {
      return null;
    }
  }

  function mediaUrl(fileId) {
    const encoded = encodeURIComponent(fileId);
    if (isTauri) {
      if (!state.mediaProxy) return "";
      return `${state.mediaProxy.base_url}/media/${encoded}?t=${encodeURIComponent(state.mediaProxy.token)}`;
    }
    return `/api/files/${encoded}?inline=1`;
  }

  function createPlayOverlaySvg() {
    const svg = document.createElementNS("http://www.w3.org/2000/svg", "svg");
    svg.setAttribute("viewBox", "0 0 24 24");
    svg.setAttribute("fill", "currentColor");
    svg.setAttribute("aria-hidden", "true");
    const poly = document.createElementNS("http://www.w3.org/2000/svg", "polygon");
    poly.setAttribute("points", "8 5 19 12 8 19 8 5");
    svg.appendChild(poly);
    return svg;
  }

  function classifyFileBadge(name, mime) {
    const ext = (String(name || "").includes(".") ? String(name).split(".").pop() : "").toLowerCase();
    if (ext === "apk" || ext === "apks" || ext === "xapk" || mime === "application/vnd.android.package-archive") {
      return { cat: "apk", label: ext === "apks" ? "APKS" : "APK" };
    }
    if (ext === "pdf" || mime === "application/pdf") {
      return { cat: "pdf", label: "PDF" };
    }
    if (["zip", "rar", "7z", "tar", "gz", "xz", "bz2"].includes(ext)) {
      return { cat: "archive", label: ext.toUpperCase() };
    }
    if (["doc", "docx", "odt", "rtf", "ppt", "pptx"].includes(ext)) {
      return { cat: "doc", label: ext.slice(0, 4).toUpperCase() };
    }
    if (["xls", "xlsx", "csv", "ods"].includes(ext)) {
      return { cat: "sheet", label: ext.slice(0, 4).toUpperCase() };
    }
    if (mime.startsWith("audio/") || ["mp3", "wav", "ogg", "flac", "m4a", "aac"].includes(ext)) {
      return { cat: "audio", label: (ext || "AUD").slice(0, 4).toUpperCase() };
    }
    if (["txt", "md", "log", "json", "js", "ts", "rs", "py", "html", "css", "xml", "yml", "yaml"].includes(ext)) {
      return { cat: "code", label: ext.slice(0, 4).toUpperCase() };
    }
    if (["exe", "msi", "deb", "rpm", "dmg", "appimage"].includes(ext)) {
      return { cat: "doc", label: ext.slice(0, 4).toUpperCase() };
    }
    return { cat: "file", label: (ext || "FILE").slice(0, 4).toUpperCase() };
  }

  function createFileThumb(file) {
    if (
      typeof file.icon_data_url === "string" &&
      file.icon_data_url.startsWith("data:image/png;base64,")
    ) {
      const badge = document.createElement("span");
      badge.className = "file-badge";
      const img = document.createElement("img");
      img.className = "file-app-icon";
      img.src = file.icon_data_url;
      img.alt = "";
      badge.appendChild(img);
      return badge;
    }

    const url = mediaUrl(file.id);
    const isPhotoThumb =
      url &&
      file.mime.startsWith("image/") &&
      file.mime !== "image/svg+xml" &&
      file.size <= MAX_IMAGE_PREVIEW_BYTES;
    const isVideoThumb = url && file.mime.startsWith("video/");

    if (isPhotoThumb) {
      const btn = document.createElement("button");
      btn.type = "button";
      btn.className = "file-badge file-thumb-btn";
      btn.title = `Preview ${file.name}`;
      btn.addEventListener("click", () => openPreview(file));

      const img = document.createElement("img");
      img.className = "file-thumb-img";
      img.src = url;
      img.alt = "";
      img.loading = "lazy";
      img.decoding = "async";
      img.addEventListener("error", () => {
        btn.replaceChildren(createFileTypeSvg(file.mime));
      });
      btn.appendChild(img);
      return btn;
    }

    if (isVideoThumb) {
      const btn = document.createElement("button");
      btn.type = "button";
      btn.className = "file-badge file-thumb-btn";
      btn.title = `Play ${file.name}`;
      btn.addEventListener("click", () => openPreview(file));

      const video = document.createElement("video");
      video.className = "file-thumb-video";
      video.src = `${url}#t=0.5`;
      video.muted = true;
      video.preload = "metadata";
      video.setAttribute("playsinline", "");
      video.addEventListener("error", () => {
        btn.replaceChildren(createFileTypeSvg(file.mime));
      });

      const play = document.createElement("span");
      play.className = "file-thumb-play";
      play.appendChild(createPlayOverlaySvg());

      btn.append(video, play);
      return btn;
    }

    const cls = classifyFileBadge(file.name, file.mime);
    const badge = document.createElement("span");
    badge.className = "file-ext-badge";
    badge.dataset.cat = cls.cat;
    badge.appendChild(createFileTypeSvg(file.mime));
    const lbl = document.createElement("span");
    lbl.textContent = cls.label;
    badge.appendChild(lbl);
    return badge;
  }

  function refreshFileTimestamps() {
    if (!els.filesList) return;
    const nodes = els.filesList.querySelectorAll("[data-time-ms]");
    for (const node of nodes) {
      const ms = Number(node.dataset.timeMs);
      if (Number.isFinite(ms)) {
        node.textContent = formatTime(ms);
      }
    }
  }

  function getVisibleFiles() {
    const q = (state.fileSearchQuery || "").trim().toLowerCase();
    const filtered = state.files.filter((f) => {
      if (state.filterSender !== "all" && f.sender !== state.filterSender) return false;
      if (q) {
        const hay = `${f.name || ""} ${f.sender || ""}`.toLowerCase();
        if (!hay.includes(q)) return false;
      }
      return true;
    });
    const sorted = filtered.slice();
    switch (state.sortBy) {
      case "name":
        sorted.sort((a, b) => a.name.localeCompare(b.name));
        break;
      case "size":
        sorted.sort((a, b) => b.size - a.size);
        break;
      case "sender":
        sorted.sort((a, b) => a.sender.localeCompare(b.sender) || b.created_at - a.created_at);
        break;
      default:
        sorted.sort((a, b) => b.created_at - a.created_at);
        break;
    }
    return sorted;
  }

  function renderSenderFilterBar() {
    if (!els.filesToolbar || !els.senderFilterBar) return;
    if (state.files.length === 0) {
      els.filesToolbar.hidden = true;
      return;
    }
    els.filesToolbar.hidden = false;

    const senders = [];
    for (const f of state.files) {
      if (f.sender && !senders.includes(f.sender)) senders.push(f.sender);
    }
    if (state.filterSender !== "all" && !senders.includes(state.filterSender)) {
      state.filterSender = "all";
    }

    const frag = document.createDocumentFragment();
    const makeChip = (value, label) => {
      const btn = document.createElement("button");
      btn.type = "button";
      const active = state.filterSender === value;
      btn.className = `filter-chip${active ? " is-selected" : ""}`;
      btn.setAttribute("role", "tab");
      btn.setAttribute("aria-selected", active ? "true" : "false");
      btn.textContent = label;
      btn.addEventListener("click", () => {
        if (state.filterSender !== value) {
          state.filterSender = value;
          renderFiles(true);
        }
      });
      return btn;
    };

    frag.appendChild(makeChip("all", t("all_senders", { n: state.files.length })));
    for (const s of senders) {
      const cnt = state.files.filter((f) => f.sender === s).length;
      frag.appendChild(makeChip(s, `${s} (${cnt})`));
    }
    els.senderFilterBar.replaceChildren(frag);
  }

  function updateSelectionBar(visibleFiles) {
    if (!els.selectionBar) return;
    if (!state.selectMode || state.files.length === 0) {
      els.selectionBar.hidden = true;
      if (els.filesSelectBtn) els.filesSelectBtn.textContent = t("select");
      return;
    }
    els.selectionBar.hidden = false;
    if (els.filesSelectBtn) els.filesSelectBtn.textContent = t("done");

    const visibleIds = new Set(visibleFiles.map((f) => f.id));
    for (const id of Array.from(state.selectedFileIds)) {
      if (!visibleIds.has(id)) state.selectedFileIds.delete(id);
    }

    const count = state.selectedFileIds.size;
    if (els.selectionCount) els.selectionCount.textContent = t("selected_count", { n: count });
    if (els.selectionDownloadBtn) {
      els.selectionDownloadBtn.disabled = count === 0;
      els.selectionDownloadBtn.textContent = count > 0 ? `${t("download")} (${count})` : t("download");
    }
    if (els.selectionRemoveBtn) {
      els.selectionRemoveBtn.disabled = count === 0;
      els.selectionRemoveBtn.textContent = count > 0 ? `${t("remove")} (${count})` : t("remove");
    }
    if (els.selectionSelectAll) {
      const allSelected = visibleFiles.length > 0 && count === visibleFiles.length;
      els.selectionSelectAll.textContent = allSelected ? t("clear_all") : t("select_all");
    }
  }

  function renderFiles(force = false) {
    els.filesCount.textContent = String(state.files.length);
    els.mobileFilesBadge.textContent = String(state.files.length);
    els.mobileFilesBadge.hidden = state.files.length === 0;

    renderSenderFilterBar();
    if (els.filesSearchWrap) {
      els.filesSearchWrap.hidden = state.files.length < 2;
      if (state.files.length < 2 && state.fileSearchQuery) {
        state.fileSearchQuery = "";
        if (els.filesSearch) els.filesSearch.value = "";
      }
    }

    if (state.files.length === 0) {
      state.lastFilesSig = "";
      state.selectMode = false;
      state.selectedFileIds.clear();
      updateSelectionBar([]);
      if (els.filesEmpty) {
        const firstP = els.filesEmpty.querySelector("p");
        if (firstP) firstP.textContent = t("files_empty_title");
        els.filesEmpty.hidden = false;
      }
      els.filesList.hidden = true;
      els.filesList.replaceChildren();
      return;
    }

    const visibleFiles = getVisibleFiles();
    updateSelectionBar(visibleFiles);

    const avatarSig = state.peers.map((p) => `${p.name}:${p.avatar ? p.avatar.length : 0}`).join(",");
    const sig = `${state.lang}|${state.fileSearchQuery}|${avatarSig}|${state.mediaProxy ? state.mediaProxy.base_url : ""}|${state.filterSender}|${state.sortBy}|${state.selectMode ? 1 : 0}|${Array.from(state.selectedFileIds).sort().join(",")}|${visibleFiles.map((f) => `${f.id}:${(f.downloaded_by || []).join(";")}:${f.icon_data_url ? 1 : 0}`).join(",")}`;
    if (!force && sig === state.lastFilesSig && els.filesList.children.length > 0) {
      refreshFileTimestamps();
      return;
    }
    state.lastFilesSig = sig;

    if (els.filesEmpty) {
      const firstP = els.filesEmpty.querySelector("p");
      if (firstP) {
        firstP.textContent =
          visibleFiles.length === 0 && state.fileSearchQuery
            ? t("no_files_match")
            : t("files_empty_title");
      }
      els.filesEmpty.hidden = visibleFiles.length > 0;
    }
    els.filesList.hidden = visibleFiles.length === 0;
    if (visibleFiles.length === 0) {
      els.filesList.replaceChildren();
      return;
    }

    const frag = document.createDocumentFragment();
    for (const file of visibleFiles) {
      const isSelected = state.selectMode && state.selectedFileIds.has(file.id);
      const li = document.createElement("li");
      li.className = `file-row${isSelected ? " is-selected" : ""}`;

      const main = document.createElement("div");
      main.className = "file-main";

      if (state.selectMode) {
        const chk = document.createElement("input");
        chk.type = "checkbox";
        chk.className = "file-check";
        chk.checked = isSelected;
        chk.setAttribute("aria-label", `Select ${file.name}`);
        chk.addEventListener("change", () => {
          if (chk.checked) {
            state.selectedFileIds.add(file.id);
          } else {
            state.selectedFileIds.delete(file.id);
          }
          li.classList.toggle("is-selected", chk.checked);
          updateSelectionBar(getVisibleFiles());
        });
        main.appendChild(chk);
      }

      const badge = createFileThumb(file);

      const info = document.createElement("div");
      info.className = "file-info";

      const name = document.createElement("span");
      name.className = "file-name";
      name.textContent = file.name;
      name.title = file.name;

      const meta = document.createElement("div");
      meta.className = "file-meta";

      const sizeSpan = document.createElement("span");
      sizeSpan.className = "mono";
      sizeSpan.textContent = formatBytes(file.size);

      const senderSpan = document.createElement("span");
      senderSpan.className = "sender-inline";
      senderSpan.append(
        createAvatarNode(file.sender, findPeerAvatarByName(file.sender), "avatar-xs"),
        document.createTextNode(t("from_sender", { name: file.sender }))
      );

      const timeSpan = document.createElement("span");
      timeSpan.dataset.timeMs = String(file.created_at);
      timeSpan.textContent = formatTime(file.created_at);

      meta.append(sizeSpan, senderSpan, timeSpan);
      info.append(name, meta);

      if (Array.isArray(file.downloaded_by) && file.downloaded_by.length > 0) {
        const dlBy = document.createElement("div");
        dlBy.className = "file-downloaded";
        dlBy.textContent = t("downloaded_by", { names: file.downloaded_by.join(", ") });
        info.appendChild(dlBy);
      }

      main.append(badge, info);

      const actions = document.createElement("div");
      actions.className = "file-actions";

      if (canPreview(file.mime)) {
        const previewBtn = document.createElement("button");
        previewBtn.type = "button";
        previewBtn.className = "btn btn-ghost btn-xs";
        previewBtn.textContent = t("preview");
        previewBtn.addEventListener("click", () => openPreview(file));
        actions.appendChild(previewBtn);
      }

      if (isTauri) {
        const dlBtn = document.createElement("button");
        dlBtn.type = "button";
        dlBtn.className = "btn btn-xs";
        dlBtn.textContent = t("download");
        dlBtn.addEventListener("click", () => downloadNativeFile(file, dlBtn));
        actions.appendChild(dlBtn);
      } else {
        const dl = document.createElement("a");
        dl.className = "btn btn-xs";
        dl.href = `/api/files/${encodeURIComponent(file.id)}`;
        dl.download = file.name;
        dl.textContent = t("download");
        actions.appendChild(dl);
      }

      const delBtn = document.createElement("button");
      delBtn.type = "button";
      delBtn.className = "btn btn-danger-ghost btn-xs";
      delBtn.textContent = t("remove");
      delBtn.addEventListener("click", () => deleteFile(file.id));
      actions.appendChild(delBtn);

      li.append(main, actions);
      frag.appendChild(li);
    }
    els.filesList.replaceChildren(frag);
  }

  async function downloadSelectedFiles() {
    const targets = getVisibleFiles().filter((f) => state.selectedFileIds.has(f.id));
    if (targets.length === 0) return;

    const parallel = Math.max(1, Math.min(3, Number(state.transferConfig.download_parallel) || 1));

    if (!isTauri) {
      showToast(`Starting ${targets.length} downloads...`);
      for (let i = 0; i < targets.length; i += 1) {
        const file = targets[i];
        const a = document.createElement("a");
        a.href = `/api/files/${encodeURIComponent(file.id)}`;
        a.download = file.name;
        a.style.display = "none";
        document.body.appendChild(a);
        a.click();
        a.remove();
        if (i < targets.length - 1) {
          await new Promise((r) => setTimeout(r, 350));
        }
      }
      state.selectMode = false;
      state.selectedFileIds.clear();
      renderFiles(true);
      return;
    }

    if (
      state.nativeSettings?.platform === "android" &&
      (state.nativeSettings?.ask_every_time || !getAndroidSavedFolder().uri) &&
      targets.length > 1
    ) {
      showToast(t("toast_batch_tip"));
    }

    state.selectMode = false;
    state.selectedFileIds.clear();
    renderFiles(true);

    let cursor = 0;
    const worker = async () => {
      while (cursor < targets.length) {
        const file = targets[cursor];
        cursor += 1;
        await downloadNativeFile(file, null);
      }
    };
    const count = Math.min(parallel, targets.length);
    const workers = [];
    for (let i = 0; i < count; i += 1) workers.push(worker());
    await Promise.all(workers);
  }

  async function removeSelectedFiles() {
    const ids = Array.from(state.selectedFileIds);
    if (ids.length === 0) return;
    let removed = 0;
    for (const id of ids) {
      try {
        await apiJson(`/api/files/${encodeURIComponent(id)}`, { method: "DELETE" });
        state.files = state.files.filter((f) => f.id !== id);
        state.selectedFileIds.delete(id);
        removed += 1;
      } catch {
        // continue removing remaining
      }
    }
    state.selectMode = false;
    state.selectedFileIds.clear();
    renderFiles(true);
    if (removed > 0) {
      showToast(removed === 1 ? t("toast_file_removed") : t("toast_files_removed", { n: removed }));
    }
  }

  function appendLinkedText(container, text) {
    const urlPattern = /(https?:\/\/[^\s<>"']+)/g;
    let lastIdx = 0;
    let match;
    while ((match = urlPattern.exec(text)) !== null) {
      if (match.index > lastIdx) {
        container.appendChild(document.createTextNode(text.slice(lastIdx, match.index)));
      }
      const url = match[0];
      const a = document.createElement("a");
      a.href = url;
      a.target = "_blank";
      a.rel = "noopener noreferrer";
      a.textContent = url;
      container.appendChild(a);
      lastIdx = urlPattern.lastIndex;
    }
    if (lastIdx < text.length) {
      container.appendChild(document.createTextNode(text.slice(lastIdx)));
    }
  }

  function renderClips() {
    els.clipsCount.textContent = String(state.clips.length);
    els.mobileClipsBadge.textContent = String(state.clips.length);
    els.mobileClipsBadge.hidden = state.clips.length === 0;

    if (state.clips.length === 0) {
      els.clipsEmpty.hidden = false;
      els.clipsList.hidden = true;
      els.clipsList.replaceChildren();
      return;
    }

    els.clipsEmpty.hidden = true;
    els.clipsList.hidden = false;

    const frag = document.createDocumentFragment();
    for (const clip of state.clips) {
      const li = document.createElement("li");
      li.className = "clip-row";

      const textEl = document.createElement("p");
      textEl.className = "clip-text";
      appendLinkedText(textEl, clip.text);

      const footer = document.createElement("div");
      footer.className = "clip-footer";

      const meta = document.createElement("span");
      meta.className = "clip-meta";
      meta.append(
        createAvatarNode(clip.sender, findPeerAvatarByName(clip.sender), "avatar-xs"),
        document.createTextNode(`${clip.sender} · ${formatTime(clip.created_at)}`)
      );

      const actions = document.createElement("div");
      actions.className = "clip-actions";

      const copyBtn = document.createElement("button");
      copyBtn.type = "button";
      copyBtn.className = "btn btn-xs";
      copyBtn.textContent = t("copy");
      copyBtn.addEventListener("click", () => copyText(clip.text, copyBtn));

      const delBtn = document.createElement("button");
      delBtn.type = "button";
      delBtn.className = "btn btn-danger-ghost btn-xs";
      delBtn.textContent = t("remove");
      delBtn.addEventListener("click", () => deleteClip(clip.id));

      actions.append(copyBtn, delBtn);
      footer.append(meta, actions);
      li.append(textEl, footer);
      frag.appendChild(li);
    }
    els.clipsList.replaceChildren(frag);
  }

  function renderPeers() {
    els.peersCount.textContent = String(state.peers.length);
    const frag = document.createDocumentFragment();

    for (const peer of state.peers) {
      const li = document.createElement("li");
      li.className = "peer-row";

      const left = document.createElement("div");
      left.className = "peer-name-wrap";

      const avatarWrap = document.createElement("span");
      avatarWrap.className = "peer-avatar-wrap";
      avatarWrap.appendChild(createAvatarNode(peer.name, peer.avatar, "avatar-md"));

      const dot = document.createElement("span");
      dot.className = `peer-dot${peer.online ? " is-online" : ""}`;
      dot.title = peer.online ? "Online" : "Offline";
      avatarWrap.appendChild(dot);

      const name = document.createElement("span");
      name.className = "peer-name";
      const isSelf = state.peer && state.peer.id === peer.id;
      name.textContent = isSelf ? t("you_suffix", { name: peer.name }) : peer.name;

      left.append(avatarWrap, name);
      li.appendChild(left);

      if (state.peer && state.peer.is_host && !peer.is_host) {
        const kickBtn = document.createElement("button");
        kickBtn.type = "button";
        kickBtn.className = "btn btn-danger-ghost btn-xs";
        kickBtn.textContent = t("remove");
        kickBtn.addEventListener("click", () => revokePeer(peer.id));
        li.appendChild(kickBtn);
      }

      frag.appendChild(li);
    }

    els.peersList.replaceChildren(frag);
  }

  function createNetKindSvg(kind) {
    const svg = document.createElementNS("http://www.w3.org/2000/svg", "svg");
    svg.setAttribute("viewBox", "0 0 24 24");
    svg.setAttribute("fill", "none");
    svg.setAttribute("stroke", "currentColor");
    svg.setAttribute("stroke-width", "1.8");
    svg.setAttribute("stroke-linecap", "round");
    svg.setAttribute("stroke-linejoin", "round");
    svg.setAttribute("aria-hidden", "true");
    svg.classList.add("icon");

    const add = (tag, attrs) => {
      const node = document.createElementNS("http://www.w3.org/2000/svg", tag);
      for (const [k, v] of Object.entries(attrs)) node.setAttribute(k, v);
      svg.appendChild(node);
    };

    if (kind === "wifi") {
      add("path", { d: "M5 12.55a11 11 0 0 1 14.08 0" });
      add("path", { d: "M8.53 16.11a6 6 0 0 1 6.95 0" });
      add("line", { x1: "12", y1: "20", x2: "12.01", y2: "20" });
    } else if (kind === "usb") {
      add("path", { d: "M12 2v14" });
      add("path", { d: "M12 2 9 5h6z" });
      add("circle", { cx: "12", cy: "19", r: "2" });
      add("path", { d: "M12 11 7 8v3" });
      add("path", { d: "M12 9 17 6v3" });
    } else if (kind === "ethernet") {
      add("rect", { x: "3", y: "5", width: "18", height: "14", rx: "2" });
      add("path", { d: "M7 15v-2m3 2v-3m4 3v-3m3 3v-2" });
    } else if (kind === "tunnel") {
      add("path", { d: "M12 3 4 7v5c0 5 3.5 8 8 9 4.5-1 8-4 8-9V7l-8-4z" });
    } else {
      add("circle", { cx: "12", cy: "12", r: "9" });
      add("path", { d: "M3 12h18M12 3a14 14 0 0 1 0 18M12 3a14 14 0 0 0 0 18" });
    }
    return svg;
  }

  function pairInfoUrl(base = "/api/pair-info") {
    return state.selectedIp
      ? `${base}?ip=${encodeURIComponent(state.selectedIp)}`
      : base;
  }

  async function selectNetworkInterface(ip) {
    state.selectedIp = ip;
    sessionStorage.setItem("softdrop_selected_ip", ip);
    try {
      state.pairInfo = await apiJson(pairInfoUrl("/api/pair-info"));
      state.selectedIp = state.pairInfo.selected_ip || ip;
      renderPairInfo();
    } catch (err) {
      showToast(err.message, "error");
    }
  }

  function renderNetPicker() {
    if (!els.netPicker || !state.pairInfo) return;
    const list = state.pairInfo.interfaces || [];
    const activeIp = state.pairInfo.selected_ip;
    const frag = document.createDocumentFragment();

    for (const iface of list) {
      const btn = document.createElement("button");
      btn.type = "button";
      const isSelected = iface.ip === activeIp;
      btn.className = `net-chip${isSelected ? " is-selected" : ""}`;
      btn.setAttribute("role", "tab");
      btn.setAttribute("aria-selected", isSelected ? "true" : "false");
      btn.title = `${iface.label} (${iface.name}) - ${iface.ip}`;

      const labelEl = document.createElement("span");
      labelEl.textContent = iface.label;

      const nameEl = document.createElement("span");
      nameEl.className = "net-chip-name";
      nameEl.textContent = iface.name;

      btn.append(createNetKindSvg(iface.kind), labelEl, nameEl);
      btn.addEventListener("click", () => {
        if (iface.ip !== state.pairInfo?.selected_ip) {
          selectNetworkInterface(iface.ip);
        }
      });
      frag.appendChild(btn);
    }

    els.netPicker.replaceChildren(frag);
  }

  function renderPairInfo() {
    if (!state.pairInfo) return;
    renderNetPicker();
    if (state.pairInfo.qr_svg) {
      const doc = new DOMParser().parseFromString(state.pairInfo.qr_svg, "image/svg+xml");
      const svgEl = doc.documentElement;
      if (svgEl && svgEl.tagName.toLowerCase() === "svg") {
        els.qrFrame.replaceChildren(document.importNode(svgEl, true));
      }
    }
    els.lanUrlText.textContent = state.pairInfo.lan_url;
    els.pairPinText.textContent = formatPin(state.pairInfo.pin);

    const onlyLoopback =
      !state.pairInfo.selected_ip ||
      state.pairInfo.selected_ip === "127.0.0.1" ||
      (Array.isArray(state.pairInfo.interfaces) &&
        state.pairInfo.interfaces.every((i) => i.ip === "127.0.0.1"));
    if (els.qrFrame) els.qrFrame.classList.toggle("is-offline-qr", onlyLoopback);
    if (els.qrOfflineOverlay) els.qrOfflineOverlay.hidden = !onlyLoopback;
  }

  async function apiJson(url, options = {}) {
    if (isTauri) {
      const method = (options.method || "GET").toUpperCase();
      let body = null;
      if (options.body) {
        body = typeof options.body === "string" ? JSON.parse(options.body) : options.body;
      }
      try {
        return await tauriInvoke("native_api_request", { method, path: url, body });
      } catch (err) {
        const msg = String(err);
        if (msg === "UNAUTHORIZED") {
          showModeChooser("Your session ended. Choose a mode or connect again.");
          throw new Error("Unauthorized");
        }
        throw new Error(msg);
      }
    }

    const res = await fetch(url, {
      credentials: "same-origin",
      ...options,
      headers: {
        ...(options.body && !(options.body instanceof FormData)
          ? { "Content-Type": "application/json" }
          : {}),
        ...(options.headers || {}),
      },
    });
    if (res.status === 401) {
      showPairGate("Your session ended. Enter the 6-digit PIN or scan the QR code again.");
      throw new Error("Unauthorized");
    }
    if (res.status === 204) return null;
    const data = await res.json().catch(() => ({}));
    if (!res.ok) {
      throw new Error(data.error || `Request failed (${res.status})`);
    }
    return data;
  }

  function renderServerUploads() {
    const visible = state.serverUploads.filter(
      (u) => !state.activeUploadIds.has(u.id)
    );
    if (visible.length === 0) {
      els.serverUploads.hidden = true;
      els.serverUploads.replaceChildren();
      return;
    }

    els.serverUploads.hidden = false;
    const now = Date.now();
    const frag = document.createDocumentFragment();

    for (const up of visible) {
      const pct =
        up.total_size > 0
          ? Math.min(100, Math.round((up.received_bytes / up.total_size) * 100))
          : 0;
      const localAge = up._localAt ? now - up._localAt : (up.age_ms ?? 0);
      const isActiveElsewhere = Boolean(up.is_streaming) || localAge < 15000;

      const row = document.createElement("div");
      row.className = "upload-row";

      const top = document.createElement("div");
      top.className = "upload-row-top";

      const nameWrap = document.createElement("div");
      nameWrap.className = "upload-name-wrap";

      const dirBadge = document.createElement("span");
      dirBadge.className = "transfer-dir";
      dirBadge.dataset.dir = "upload";
      dirBadge.textContent = isActiveElsewhere ? t("uploading_badge") : t("paused_badge");

      const nameEl = document.createElement("span");
      nameEl.className = "upload-name";
      nameEl.textContent = up.name;
      nameEl.title = up.name;

      nameWrap.append(dirBadge, nameEl);

      if (up.sender) {
        const peerEl = document.createElement("span");
        peerEl.className = "upload-peer";
        peerEl.textContent = up.sender;
        peerEl.title = up.sender;
        nameWrap.appendChild(peerEl);
      }

      const statsEl = document.createElement("div");
      statsEl.className = "upload-stats mono";

      const labelEl = document.createElement("span");
      if (isActiveElsewhere) {
        const speedPart = up.speed_bps > 0 ? ` · ${formatBytes(up.speed_bps)}/s` : "";
        labelEl.textContent =
          up.total_size > 0
            ? `${pct}% · ${formatBytes(up.received_bytes)} / ${formatBytes(up.total_size)}${speedPart}`
            : `${formatBytes(up.received_bytes)}${speedPart}`;
      } else {
        labelEl.textContent = `${pct}%`;
      }

      statsEl.appendChild(labelEl);

      if (!isActiveElsewhere && !up.is_streaming) {
        const resumeBtn = document.createElement("button");
        resumeBtn.type = "button";
        resumeBtn.className = "btn btn-primary btn-xs";
        resumeBtn.textContent = t("resume");
        resumeBtn.title = "Pick the same file to continue where it stopped";
        resumeBtn.addEventListener("click", () => {
          showToast(`Select "${up.name}" to resume from ${pct}%`);
          triggerFilePicker();
        });
        statsEl.appendChild(resumeBtn);
      }

      const discardBtn = document.createElement("button");
      discardBtn.type = "button";
      discardBtn.className = "btn btn-danger-ghost btn-xs";
      discardBtn.textContent = isActiveElsewhere ? t("cancel") : t("discard");
      discardBtn.addEventListener("click", () => discardServerUpload(up.id));
      statsEl.appendChild(discardBtn);

      top.append(nameWrap, statsEl);

      const track = document.createElement("div");
      track.className = "progress-track";
      const fill = document.createElement("div");
      fill.className = "progress-fill";
      fill.dataset.dir = "upload";
      if (up.total_size > 0) {
        fill.style.width = `${pct}%`;
      } else {
        fill.classList.add("is-indeterminate");
      }
      track.appendChild(fill);

      row.append(top, track);
      frag.appendChild(row);
    }

    els.serverUploads.replaceChildren(frag);
  }

  function renderServerDownloads() {
    if (!els.serverDownloads) return;
    const visible = state.serverDownloads.filter(
      (d) => !state.activeDownloadFileIds.has(d.file_id)
    );
    if (visible.length === 0) {
      els.serverDownloads.hidden = true;
      els.serverDownloads.replaceChildren();
      return;
    }

    els.serverDownloads.hidden = false;
    const frag = document.createDocumentFragment();

    for (const dl of visible) {
      const pct =
        dl.total_bytes > 0
          ? Math.min(100, Math.round((dl.sent_bytes / dl.total_bytes) * 100))
          : 0;

      const row = document.createElement("div");
      row.className = "upload-row";

      const top = document.createElement("div");
      top.className = "upload-row-top";

      const nameWrap = document.createElement("div");
      nameWrap.className = "upload-name-wrap";

      const dirBadge = document.createElement("span");
      dirBadge.className = "transfer-dir";
      dirBadge.dataset.dir = "download";
      dirBadge.textContent = t("downloading_badge");

      const nameEl = document.createElement("span");
      nameEl.className = "upload-name";
      nameEl.textContent = dl.name;
      nameEl.title = dl.name;

      nameWrap.append(dirBadge, nameEl);

      if (dl.receiver) {
        const peerEl = document.createElement("span");
        peerEl.className = "upload-peer";
        peerEl.textContent = dl.receiver;
        peerEl.title = dl.receiver;
        nameWrap.appendChild(peerEl);
      }

      const statsEl = document.createElement("div");
      statsEl.className = "upload-stats mono";

      const speedPart = dl.speed_bps > 0 ? ` · ${formatBytes(dl.speed_bps)}/s` : "";
      const labelEl = document.createElement("span");
      labelEl.textContent =
        dl.total_bytes > 0
          ? `${pct}% · ${formatBytes(dl.sent_bytes)} / ${formatBytes(dl.total_bytes)}${speedPart}`
          : `${formatBytes(dl.sent_bytes)}${speedPart}`;

      statsEl.appendChild(labelEl);
      top.append(nameWrap, statsEl);

      const track = document.createElement("div");
      track.className = "progress-track";
      const fill = document.createElement("div");
      fill.className = "progress-fill";
      fill.dataset.dir = "download";
      if (dl.total_bytes > 0) {
        fill.style.width = `${pct}%`;
      } else {
        fill.classList.add("is-indeterminate");
      }
      track.appendChild(fill);

      row.append(top, track);
      frag.appendChild(row);
    }

    els.serverDownloads.replaceChildren(frag);
  }

  async function discardServerUpload(id) {
    try {
      await apiJson(`/api/uploads/${encodeURIComponent(id)}`, {
        method: "DELETE",
      });
      state.serverUploads = state.serverUploads.filter((u) => u.id !== id);
      renderServerUploads();
      showToast("Incomplete transfer removed");
    } catch (err) {
      showToast(err.message, "error");
    }
  }

  async function refreshAll() {
    const [files, serverUploads, serverDownloads, clips, peers, pairInfo] = await Promise.all([
      apiJson("/api/files"),
      apiJson("/api/uploads"),
      apiJson("/api/downloads").catch(() => []),
      apiJson("/api/clips"),
      apiJson("/api/peers"),
      apiJson(pairInfoUrl("/api/pair-info")),
    ]);
    const now = Date.now();
    state.files = files;
    state.serverUploads = (serverUploads || []).map((u) => ({
      ...u,
      _localAt: now - (u.age_ms ?? 0),
    }));
    state.serverDownloads = serverDownloads || [];
    state.clips = clips;
    state.peers = peers;
    state.pairInfo = pairInfo;
    if (pairInfo?.selected_ip) state.selectedIp = pairInfo.selected_ip;
    renderFiles();
    renderServerUploads();
    renderServerDownloads();
    renderClips();
    renderPeers();
    renderPairInfo();
  }

  function triggerFilePicker() {
    if (isTauri) {
      triggerNativeUpload();
    } else {
      els.fileInput.click();
    }
  }

  async function triggerNativeUpload() {
    try {
      const created = await tauriInvoke("native_pick_and_upload");
      if (Array.isArray(created) && created.length > 0) {
        for (const item of created) {
          if (!state.files.some((f) => f.id === item.id)) {
            state.files.unshift(item);
          }
        }
        renderFiles();
        showToast(
          created.length === 1
            ? `Sent ${created[0].name}`
            : `Sent ${created.length} files`
        );
      }
    } catch (err) {
      showToast(String(err), "error");
    }
  }

  function renderNativeSettings(info) {
    state.nativeSettings = info;
    if (!info) return;

    const isAndroid = info.platform === "android";
    const androidSaf = isAndroid ? getAndroidSavedFolder() : { uri: "", label: "" };

    if (els.scanQrBtn) els.scanQrBtn.hidden = !info.has_qr_scanner;
    if (els.topbarSwitchModeBtn) els.topbarSwitchModeBtn.hidden = !isTauri;
    if (els.topbarModeLabel) {
      els.topbarModeLabel.textContent =
        info.mode === "client" ? t("mode_client") : t("mode_host");
    }

    if (els.settingsSavePath) {
      if (isAndroid) {
        if (info.ask_every_time) {
          els.settingsSavePath.textContent = androidSaf.label
            ? `${t("ask_every_time")} (${androidSaf.label})`
            : t("ask_every_time");
        } else {
          els.settingsSavePath.textContent =
            androidSaf.label || t("ask_every_time");
        }
      } else {
        els.settingsSavePath.textContent = info.ask_every_time
          ? `${t("ask_every_time")} (${info.storage_dir})`
          : info.storage_dir;
      }
    }

    if (els.askEveryTimeRow && els.askEveryTimeToggle) {
      els.askEveryTimeRow.hidden = false;
      els.askEveryTimeToggle.checked = Boolean(info.ask_every_time);
      if (els.askEveryTimeHint) {
        els.askEveryTimeHint.textContent = isAndroid
          ? t("ask_every_time_hint_android")
          : t("ask_every_time_hint_desktop");
      }
    }

    if (els.sendFolderBtn) {
      els.sendFolderBtn.hidden = !(isTauri && !isAndroid);
    }

    if (els.sendAppsBtn) {
      els.sendAppsBtn.hidden = !(
        isAndroid &&
        Boolean(getAndroidBridge() && typeof getAndroidBridge().loadInstalledApps === "function")
      );
    }

    if (els.changeFolderBtn) {
      const canPick = Boolean(info.can_pick_folder) || Boolean(getAndroidBridge());
      els.changeFolderBtn.hidden = !canPick;
      els.changeFolderBtn.textContent = isAndroid
        ? androidSaf.label
          ? t("change_default_folder")
          : t("choose_default_folder")
        : t("change_save_folder");
    }

    if (els.resetFolderBtn) {
      els.resetFolderBtn.hidden = !(isAndroid && Boolean(androidSaf.uri));
    }

    if (els.sdcardUploadHint) els.sdcardUploadHint.hidden = !isAndroid;

    if (els.storageVolumes) {
      const volumes = Array.isArray(info.storage_volumes) ? info.storage_volumes : [];
      if (volumes.length > 0 && isAndroid) {
        els.storageVolumes.hidden = false;
        els.storageVolumes.className = "volume-chips";
        const frag = document.createDocumentFragment();
        for (const vol of volumes) {
          if (vol.name === "App storage") continue;
          const chip = document.createElement("span");
          chip.className = "volume-chip";
          chip.dataset.kind = vol.kind;
          chip.textContent = vol.kind === "sdcard" ? `${vol.name} ready` : vol.name;
          frag.appendChild(chip);
        }
        els.storageVolumes.replaceChildren(frag);
      } else {
        els.storageVolumes.hidden = true;
        els.storageVolumes.replaceChildren();
      }
    }

    if (info.transfer_config) {
      state.transferConfig = { ...info.transfer_config };
    }
    renderTransferConfigUi();

    if (els.diagVersion) els.diagVersion.textContent = info.version;
    if (els.aboutVersion) els.aboutVersion.textContent = `v${info.version}`;
    if (els.diagPlatform) els.diagPlatform.textContent = info.platform;
    if (els.diagMode) els.diagMode.textContent = info.mode || "idle";
    if (els.diagTarget) els.diagTarget.textContent = info.target_url || "not connected";
  }

  function renderTransferConfigUi() {
    const cfg = state.transferConfig || TRANSFER_PRESETS.auto;
    if (els.presetBtns) {
      els.presetBtns.forEach((btn) => {
        btn.classList.toggle("is-selected", btn.dataset.preset === cfg.preset);
      });
    }
    if (els.segBtns) {
      els.segBtns.forEach((btn) => {
        const key = btn.dataset.cfg;
        const val = Number(btn.dataset.val);
        const active = key && Number(cfg[key]) === val;
        btn.classList.toggle("is-selected", Boolean(active));
        btn.setAttribute("aria-pressed", active ? "true" : "false");
      });
    }

    if (els.cfgRamNote) {
      const effectiveChunk = cfg.upload_chunk_mb > 0 ? cfg.upload_chunk_mb : 4;
      const ramMb = effectiveChunk * cfg.upload_parallel;
      const isHigh = ramMb >= 32;
      els.cfgRamNote.classList.toggle("is-warn", isHigh);
      els.cfgRamNote.textContent = isHigh
        ? t("ram_warn", { mb: ramMb })
        : t("ram_safe", { mb: ramMb });
    }
  }

  async function saveTransferConfig(nextCfg) {
    state.transferConfig = { ...nextCfg };
    renderTransferConfigUi();
    try {
      localStorage.setItem("softdrop_transfer_cfg", JSON.stringify(state.transferConfig));
    } catch {
      // ignore
    }
    if (isTauri) {
      try {
        const updated = await tauriInvoke("native_set_transfer_config", {
          config: state.transferConfig,
        });
        renderNativeSettings(updated);
      } catch (err) {
        showToast(String(err), "error");
      }
    }
  }

  async function loadNativeSettings() {
    renderTransferConfigUi();
    if (!isTauri) {
      if (els.topbarSwitchModeBtn) els.topbarSwitchModeBtn.hidden = true;
      if (els.diagMode) els.diagMode.textContent = state.peer?.is_host ? "host" : "client";
      if (els.diagTarget) els.diagTarget.textContent = location.origin;
      return null;
    }
    try {
      const info = await tauriInvoke("native_get_settings");
      renderNativeSettings(info);
      return info;
    } catch {
      return null;
    }
  }

  function handleNativeTransferProgress(p) {
    if (!p || !p.id) return;
    const isActive = p.status === "active" || p.status === "uploading" || p.status === "downloading";
    const direction = p.direction === "download" ? "download" : "upload";

    if (p.server_upload_id) {
      if (isActive) {
        state.activeUploadIds.add(p.server_upload_id);
        renderServerUploads();
      } else {
        state.activeUploadIds.delete(p.server_upload_id);
      }
    }

    let entry = state.nativeTransferRows.get(p.id);
    const isNewEntry = !entry && isActive;
    if (isNewEntry) {
      els.uploadQueue.hidden = false;
      const row = document.createElement("div");
      row.className = "upload-row";

      const top = document.createElement("div");
      top.className = "upload-row-top";

      const nameWrap = document.createElement("div");
      nameWrap.className = "upload-name-wrap";

      const dirBadge = document.createElement("span");
      dirBadge.className = "transfer-dir";
      dirBadge.dataset.dir = direction;
      dirBadge.textContent = direction === "download" ? "Downloading" : "Sending";

      const nameEl = document.createElement("span");
      nameEl.className = "upload-name";
      nameEl.textContent = p.name;
      nameEl.title = p.name;

      nameWrap.append(dirBadge, nameEl);

      const statsEl = document.createElement("div");
      statsEl.className = "upload-stats mono";

      const pctEl = document.createElement("span");
      pctEl.textContent = "0%";

      const cancelBtn = document.createElement("button");
      cancelBtn.type = "button";
      cancelBtn.className = "btn btn-ghost btn-xs";
      cancelBtn.textContent = "Cancel";
      cancelBtn.addEventListener("click", () => {
        cancelBtn.disabled = true;
        tauriInvoke("native_cancel_transfer", { transferId: p.id }).catch(() => {});
      });

      statsEl.append(pctEl, cancelBtn);
      top.append(nameWrap, statsEl);

      const track = document.createElement("div");
      track.className = "progress-track";
      const fill = document.createElement("div");
      fill.className = "progress-fill";
      fill.dataset.dir = direction;
      track.appendChild(fill);

      row.append(top, track);
      els.uploadQueue.appendChild(row);
      entry = { row, fill, pctEl, serverId: p.server_upload_id || null };
      state.nativeTransferRows.set(p.id, entry);
      state.activeTransfersCount += 1;
    }

    if (!entry) return;
    if (p.server_upload_id) entry.serverId = p.server_upload_id;

    if (!isActive) {
      if (entry.serverId) state.activeUploadIds.delete(entry.serverId);
      entry.row.remove();
      state.nativeTransferRows.delete(p.id);
      state.activeTransfersCount = Math.max(0, state.activeTransfersCount - 1);
      if (els.uploadQueue.children.length === 0) {
        els.uploadQueue.hidden = true;
      }
      renderServerUploads();
      syncAndroidTransferService("", "", -2, true);
      if (p.status === "cancelled_by_host") {
        showToast(t("toast_cancelled_by_host", { name: p.name }));
      }
      return;
    }

    const actionWord = direction === "download" ? "Downloading" : "Sending";
    if (p.total > 0) {
      const pct = Math.min(100, Math.round((p.loaded / p.total) * 100));
      entry.fill.classList.remove("is-indeterminate");
      entry.fill.style.width = `${pct}%`;
      const detail = p.note
        ? `${pct}% · ${p.note}`
        : `${pct}% · ${formatBytes(p.loaded)} / ${formatBytes(p.total)} · ${formatBytes(p.speed_bps)}/s`;
      entry.pctEl.textContent = detail;
      syncAndroidTransferService(`${actionWord} ${p.name}`, detail, pct, isNewEntry);
    } else {
      entry.fill.classList.add("is-indeterminate");
      const detail = p.note
        ? `${formatBytes(p.loaded)} · ${p.note}`
        : `${formatBytes(p.loaded)} · ${formatBytes(p.speed_bps)}/s`;
      entry.pctEl.textContent = detail;
      syncAndroidTransferService(`${actionWord} ${p.name}`, detail, -1, isNewEntry);
    }
  }

  function uploadFileList(fileList) {
    const files = Array.from(fileList || []);
    if (files.length === 0) return;
    for (const file of files) {
      uploadSingleFile(file);
    }
  }

  function uploadSingleFile(file) {
    els.uploadQueue.hidden = false;

    const row = document.createElement("div");
    row.className = "upload-row";

    const top = document.createElement("div");
    top.className = "upload-row-top";

    const nameWrap = document.createElement("div");
    nameWrap.className = "upload-name-wrap";

    const dirBadge = document.createElement("span");
    dirBadge.className = "transfer-dir";
    dirBadge.dataset.dir = "upload";
    dirBadge.textContent = "Sending";

    const nameEl = document.createElement("span");
    nameEl.className = "upload-name";
    nameEl.textContent = file.name;
    nameEl.title = file.name;

    nameWrap.append(dirBadge, nameEl);

    const statsEl = document.createElement("div");
    statsEl.className = "upload-stats mono";

    const pctEl = document.createElement("span");
    pctEl.textContent = "0%";

    const cancelBtn = document.createElement("button");
    cancelBtn.type = "button";
    cancelBtn.className = "btn btn-ghost btn-xs";
    cancelBtn.textContent = "Cancel";

    statsEl.append(pctEl, cancelBtn);
    top.append(nameWrap, statsEl);

    const track = document.createElement("div");
    track.className = "progress-track";
    const fill = document.createElement("div");
    fill.className = "progress-fill";
    fill.dataset.dir = "upload";
    track.appendChild(fill);

    row.append(top, track);
    els.uploadQueue.appendChild(row);

    state.activeTransfersCount += 1;
    let cleanedUp = false;
    const cleanup = () => {
      if (cleanedUp) return;
      cleanedUp = true;
      state.activeTransfersCount = Math.max(0, state.activeTransfersCount - 1);
      row.remove();
      if (els.uploadQueue.children.length === 0) {
        els.uploadQueue.hidden = true;
      }
      renderServerUploads();
    };

    const CHUNK_THRESHOLD = 2 * 1024 * 1024;
    if (file.size > CHUNK_THRESHOLD) {
      uploadChunkedFile(file, { fill, pctEl, cancelBtn, cleanup });
      return;
    }

    const xhr = new XMLHttpRequest();
    const startedAt = performance.now();

    cancelBtn.addEventListener("click", () => {
      xhr.abort();
      cleanup();
      showToast(`Cancelled ${file.name}`);
    });

    xhr.upload.addEventListener("progress", (ev) => {
      if (!ev.lengthComputable) return;
      const pct = Math.min(100, Math.round((ev.loaded / ev.total) * 100));
      const elapsedSec = Math.max(0.05, (performance.now() - startedAt) / 1000);
      const speed = ev.loaded / elapsedSec;
      fill.style.width = `${pct}%`;
      pctEl.textContent = `${pct}% · ${formatBytes(speed)}/s`;
    });

    xhr.addEventListener("load", () => {
      cleanup();
      if (xhr.status >= 200 && xhr.status < 300) {
        try {
          const created = JSON.parse(xhr.responseText);
          for (const item of created) {
            if (!state.files.some((f) => f.id === item.id)) {
              state.files.unshift(item);
            }
          }
          renderFiles();
        } catch {
          refreshAll().catch(() => {});
        }
        showToast(`Sent ${file.name}`);
      } else if (xhr.status === 401) {
        showPairGate("Your session ended. Pair this device again.");
      } else {
        showToast(`Could not send ${file.name}`, "error");
      }
    });

    xhr.addEventListener("error", () => {
      cleanup();
      showToast(`Upload failed for ${file.name}. Check your Wi-Fi connection.`, "error");
    });

    xhr.open("POST", `/api/files/stream?name=${encodeURIComponent(file.name)}`);
    xhr.setRequestHeader("Content-Type", "application/octet-stream");
    xhr.withCredentials = true;
    xhr.send(file);
  }

  async function uploadChunkedFile(file, ui) {
    const cfg = state.transferConfig || TRANSFER_PRESETS.auto;
    const CHUNK_SIZE =
      cfg.upload_chunk_mb > 0
        ? cfg.upload_chunk_mb * 1024 * 1024
        : file.size <= 20 * 1024 * 1024
          ? 2 * 1024 * 1024
          : 4 * 1024 * 1024;
    const CONCURRENCY = Math.max(1, Math.min(6, Number(cfg.upload_parallel) || 4));
    const MAX_RETRIES = Math.max(3, Math.min(10, Number(cfg.max_retries) || 6));

    let cancelled = false;
    let cancelledByHost = false;
    let uploadId = null;
    const activeXhrs = new Set();
    let wakeLock = null;

    if (navigator.wakeLock) {
      try {
        wakeLock = await navigator.wakeLock.request("screen");
      } catch {
        wakeLock = null;
      }
    }

    const releaseWakeLock = () => {
      if (wakeLock) {
        wakeLock.release().catch(() => {});
        wakeLock = null;
      }
    };

    const abortByHost = () => {
      if (cancelled) return;
      cancelled = true;
      cancelledByHost = true;
      for (const x of activeXhrs) x.abort();
      activeXhrs.clear();
      if (uploadId) {
        state.activeUploadIds.delete(uploadId);
        state.localUploadAborts.delete(uploadId);
      }
      releaseWakeLock();
      ui.cleanup();
      showToast(t("toast_cancelled_by_host", { name: file.name }));
    };

    ui.cancelBtn.addEventListener("click", () => {
      if (cancelled) return;
      cancelled = true;
      for (const x of activeXhrs) x.abort();
      activeXhrs.clear();
      if (uploadId) {
        state.activeUploadIds.delete(uploadId);
        state.localUploadAborts.delete(uploadId);
        fetch(`/api/uploads/${encodeURIComponent(uploadId)}`, {
          method: "DELETE",
          credentials: "same-origin",
        }).catch(() => {});
      }
      releaseWakeLock();
      ui.cleanup();
      showToast(t("toast_cancelled", { name: file.name }));
    });

    try {
      const init = await apiJson("/api/uploads/init", {
        method: "POST",
        body: JSON.stringify({
          name: file.name,
          size: file.size,
          chunk_size: CHUNK_SIZE,
        }),
      });
      if (cancelled) return;

      uploadId = init.id;
      state.activeUploadIds.add(uploadId);
      state.localUploadAborts.set(uploadId, abortByHost);
      renderServerUploads();

      const chunkSize = init.chunk_size;
      const totalChunks = Math.ceil(file.size / chunkSize);
      const alreadyDone = new Set(init.received_chunks || []);
      const chunkLoaded = new Array(totalChunks).fill(0);
      let resumedBytes = 0;
      const pendingIndices = [];

      for (let i = 0; i < totalChunks; i += 1) {
        const start = i * chunkSize;
        const size = Math.min(chunkSize, file.size - start);
        if (alreadyDone.has(i)) {
          chunkLoaded[i] = size;
          resumedBytes += size;
        } else {
          pendingIndices.push(i);
        }
      }

      const startedAt = performance.now();
      let queuePos = 0;

      const updateProgress = (note) => {
        let totalLoaded = 0;
        for (let i = 0; i < totalChunks; i += 1) totalLoaded += chunkLoaded[i];
        const pct = Math.min(100, Math.round((totalLoaded / file.size) * 100));
        const elapsedSec = Math.max(0.05, (performance.now() - startedAt) / 1000);
        const sessionBytes = Math.max(0, totalLoaded - resumedBytes);
        const speed = sessionBytes / elapsedSec;
        ui.fill.style.width = `${pct}%`;
        ui.pctEl.textContent = note
          ? `${pct}% · ${note}`
          : `${pct}% · ${formatBytes(speed)}/s`;
      };

      if (resumedBytes > 0) {
        const pct = Math.min(100, Math.round((resumedBytes / file.size) * 100));
        updateProgress("resuming");
        showToast(`Resuming ${file.name} from ${pct}%`);
      }

      const sendOneChunk = async (index) => {
        const start = index * chunkSize;
        const end = Math.min(file.size, start + chunkSize);
        const slice = file.slice(start, end);
        const buffer = await slice.arrayBuffer();
        if (cancelled) throw Object.assign(new Error("Aborted"), { fatal: true });

        return new Promise((resolve, reject) => {
          const xhr = new XMLHttpRequest();
          activeXhrs.add(xhr);

          xhr.upload.addEventListener("progress", (ev) => {
            if (!ev.lengthComputable) return;
            chunkLoaded[index] = Math.min(buffer.byteLength, ev.loaded);
            updateProgress();
          });

          xhr.addEventListener("load", () => {
            activeXhrs.delete(xhr);
            if (xhr.status >= 200 && xhr.status < 300) {
              chunkLoaded[index] = buffer.byteLength;
              updateProgress();
              resolve();
            } else if (xhr.status === 404 || xhr.status === 410) {
              reject(
                Object.assign(new Error("Cancelled by host"), {
                  fatal: true,
                  cancelledByHost: true,
                })
              );
            } else if (xhr.status === 401) {
              reject(Object.assign(new Error("Unauthorized"), { fatal: true }));
            } else {
              reject(new Error(`HTTP ${xhr.status}`));
            }
          });

          xhr.addEventListener("error", () => {
            activeXhrs.delete(xhr);
            reject(new Error("Network error"));
          });

          xhr.addEventListener("abort", () => {
            activeXhrs.delete(xhr);
            reject(Object.assign(new Error("Aborted"), { fatal: true }));
          });

          xhr.open(
            "PUT",
            `/api/uploads/${encodeURIComponent(uploadId)}/chunk/${index}`
          );
          xhr.setRequestHeader("Content-Type", "application/octet-stream");
          xhr.withCredentials = true;
          xhr.send(buffer);
        });
      };

      const worker = async () => {
        while (!cancelled) {
          if (queuePos >= pendingIndices.length) return;
          const index = pendingIndices[queuePos];
          queuePos += 1;

          let attempt = 0;
          while (!cancelled) {
            try {
              await sendOneChunk(index);
              break;
            } catch (err) {
              if (cancelled || err.fatal) throw err;
              attempt += 1;
              chunkLoaded[index] = 0;
              if (attempt > MAX_RETRIES) {
                throw new Error(`Wi-Fi dropped while sending ${file.name}`);
              }
              updateProgress(`retrying (${attempt}/${MAX_RETRIES})`);
              await new Promise((r) => setTimeout(r, Math.min(4000, 700 * attempt)));
            }
          }
        }
      };

      const workers = [];
      const count = Math.min(CONCURRENCY, pendingIndices.length);
      for (let i = 0; i < count; i += 1) workers.push(worker());
      await Promise.all(workers);
      if (cancelled) return;

      const created = await apiJson(
        `/api/uploads/${encodeURIComponent(uploadId)}/complete`,
        { method: "POST" }
      );
      state.activeUploadIds.delete(uploadId);
      state.localUploadAborts.delete(uploadId);
      releaseWakeLock();
      ui.cleanup();

      for (const item of created) {
        if (!state.files.some((f) => f.id === item.id)) {
          state.files.unshift(item);
        }
      }
      renderFiles();
      showToast(t("toast_sent_file", { name: file.name }));
    } catch (err) {
      if (uploadId) {
        state.activeUploadIds.delete(uploadId);
        state.localUploadAborts.delete(uploadId);
      }
      releaseWakeLock();
      if (err && err.cancelledByHost) {
        abortByHost();
        return;
      }
      if (!cancelled && !cancelledByHost) {
        ui.cleanup();
        if (err.message === "Unauthorized") {
          showPairGate("Your session ended. Pair this device again.");
        } else {
          showToast(
            `${err.message || `Upload paused for ${file.name}`}. Tap Resume to continue.`,
            "error"
          );
        }
      }
    }
  }

  async function deleteFile(id) {
    try {
      await apiJson(`/api/files/${encodeURIComponent(id)}`, { method: "DELETE" });
      state.files = state.files.filter((f) => f.id !== id);
      renderFiles();
      showToast(t("toast_file_removed"));
    } catch (err) {
      showToast(err.message, "error");
    }
  }

  async function deleteClip(id) {
    try {
      await apiJson(`/api/clips/${encodeURIComponent(id)}`, { method: "DELETE" });
      state.clips = state.clips.filter((c) => c.id !== id);
      renderClips();
      showToast(t("toast_note_removed"));
    } catch (err) {
      showToast(err.message, "error");
    }
  }

  async function revokePeer(id) {
    try {
      await apiJson(`/api/peers/${encodeURIComponent(id)}/revoke`, { method: "POST" });
      showToast(t("toast_device_removed"));
    } catch (err) {
      showToast(err.message, "error");
    }
  }

  function stopPreviewMedia() {
    if (!els.previewBody) return;
    const mediaEls = els.previewBody.querySelectorAll("video, audio");
    for (const el of mediaEls) {
      try {
        el.pause();
        el.removeAttribute("src");
        el.load();
      } catch {
        // ignore
      }
    }
  }

  async function openPreview(file) {
    state.previewFile = file;
    state.previewReqId += 1;
    const reqId = state.previewReqId;

    stopPreviewMedia();
    els.previewTitle.textContent = file.name;
    els.previewSub.textContent = `${formatBytes(file.size)} · ${file.mime}`;
    els.previewBody.replaceChildren();

    if (isTauri) {
      els.previewDownload.removeAttribute("href");
      els.previewDownload.removeAttribute("download");
      if (!state.mediaProxy) await loadMediaProxy();
    } else {
      els.previewDownload.href = `/api/files/${encodeURIComponent(file.id)}`;
      els.previewDownload.download = file.name;
    }

    const streamUrl = mediaUrl(file.id);

    if (file.mime === "text/plain") {
      const wrap = document.createElement("div");
      wrap.className = "preview-text-wrap";
      const pre = document.createElement("pre");
      pre.textContent = "Loading text preview...";
      wrap.appendChild(pre);
      els.previewBody.appendChild(wrap);
      els.previewDialog.showModal();

      try {
        let text = "";
        let truncated = false;
        if (isTauri) {
          const res = await tauriInvoke("native_fetch_preview", {
            fileId: file.id,
            mime: file.mime,
          });
          text = res.text || "";
          truncated = Boolean(res.truncated);
        } else {
          const res = await fetch(streamUrl, {
            credentials: "same-origin",
            headers: { Range: `bytes=0-${MAX_TEXT_PREVIEW_BYTES - 1}` },
          });
          text = await res.text();
          truncated = file.size > MAX_TEXT_PREVIEW_BYTES || res.status === 206;
        }
        if (reqId !== state.previewReqId || !els.previewDialog.open) return;
        if (truncated) {
          const notice = document.createElement("p");
          notice.className = "preview-notice";
          notice.textContent = "Showing the first 200 KB. Tap Download for the full file.";
          wrap.insertBefore(notice, pre);
        }
        pre.textContent = text;
      } catch (err) {
        if (reqId !== state.previewReqId || !els.previewDialog.open) return;
        pre.textContent = String(err || "Could not load text preview.");
      }
      return;
    }

    if (!streamUrl) {
      const msg = document.createElement("p");
      msg.className = "preview-status";
      msg.textContent = "Preview service is starting. Try again in a moment.";
      els.previewBody.appendChild(msg);
      els.previewDialog.showModal();
      return;
    }

    if (file.mime.startsWith("image/")) {
      if (file.size > MAX_IMAGE_PREVIEW_BYTES) {
        const msg = document.createElement("p");
        msg.className = "preview-status";
        msg.textContent = "Image is larger than 30 MB. Tap Download to view full resolution.";
        els.previewBody.appendChild(msg);
      } else {
        const img = document.createElement("img");
        img.src = streamUrl;
        img.alt = file.name;
        els.previewBody.appendChild(img);
      }
    } else if (file.mime.startsWith("video/")) {
      const video = document.createElement("video");
      video.src = streamUrl;
      video.controls = true;
      video.preload = "metadata";
      video.setAttribute("playsinline", "");
      els.previewBody.appendChild(video);
    } else if (file.mime.startsWith("audio/")) {
      const audio = document.createElement("audio");
      audio.src = streamUrl;
      audio.controls = true;
      audio.preload = "metadata";
      els.previewBody.appendChild(audio);
    } else if (file.mime === "application/pdf") {
      if (file.size > MAX_PDF_PREVIEW_BYTES) {
        const msg = document.createElement("p");
        msg.className = "preview-status";
        msg.textContent = "PDF is larger than 50 MB. Tap Download to open it.";
        els.previewBody.appendChild(msg);
      } else {
        const iframe = document.createElement("iframe");
        iframe.src = streamUrl;
        iframe.title = file.name;
        els.previewBody.appendChild(iframe);
      }
    }

    els.previewDialog.showModal();
  }

  function updateAppsFooter() {
    const count = state.selectedAppPackages.size;
    if (els.appsSelectedLabel) {
      els.appsSelectedLabel.textContent =
        count === 0 ? t("select_apps_hint") : t("selected_count", { n: count });
    }
    if (els.appsSendSelectedBtn) {
      els.appsSendSelectedBtn.disabled = count === 0;
      els.appsSendSelectedBtn.textContent =
        count > 0 ? `${t("send_selected")} (${count})` : t("send_selected");
    }
  }

  function renderInstalledApps() {
    if (!els.appsList || !els.appsStatus) return;
    updateAppsFooter();

    const query = (els.appsSearch?.value || "").trim().toLowerCase();
    const filtered = state.installedApps.filter((app) => {
      if (!query) return true;
      return (
        (app.name || "").toLowerCase().includes(query) ||
        (app.packageName || "").toLowerCase().includes(query)
      );
    });

    if (state.appsLoading) {
      els.appsStatus.textContent = t("loading_apps");
      els.appsStatus.hidden = false;
      els.appsList.hidden = true;
      return;
    }

    if (filtered.length === 0) {
      els.appsStatus.textContent = query ? t("no_apps_match") : t("no_apps_found");
      els.appsStatus.hidden = false;
      els.appsList.hidden = true;
      els.appsList.replaceChildren();
      return;
    }

    els.appsStatus.hidden = true;
    els.appsList.hidden = false;

    const frag = document.createDocumentFragment();
    for (const app of filtered) {
      const isSelected = state.selectedAppPackages.has(app.packageName);
      const li = document.createElement("li");
      li.className = `app-row${isSelected ? " is-selected" : ""}`;

      const chk = document.createElement("input");
      chk.type = "checkbox";
      chk.className = "app-check";
      chk.checked = isSelected;
      chk.setAttribute("aria-label", `Select ${app.name}`);

      const toggleRow = (checked) => {
        if (checked) {
          state.selectedAppPackages.add(app.packageName);
        } else {
          state.selectedAppPackages.delete(app.packageName);
        }
        chk.checked = checked;
        li.classList.toggle("is-selected", checked);
        updateAppsFooter();
      };

      chk.addEventListener("click", (ev) => ev.stopPropagation());
      chk.addEventListener("change", () => toggleRow(chk.checked));
      li.addEventListener("click", () => toggleRow(!chk.checked));

      const main = document.createElement("div");
      main.className = "app-main";

      if (app.icon) {
        const img = document.createElement("img");
        img.className = "app-icon";
        img.src = app.icon;
        img.alt = "";
        img.loading = "lazy";
        main.appendChild(img);
      } else {
        const ph = document.createElement("span");
        ph.className = "app-icon";
        main.appendChild(ph);
      }

      const info = document.createElement("div");
      info.className = "app-info";

      const nameEl = document.createElement("span");
      nameEl.className = "app-name";
      nameEl.textContent = app.name;
      nameEl.title = `${app.name} (${app.packageName})`;

      const meta = document.createElement("div");
      meta.className = "app-meta";

      const sizeEl = document.createElement("span");
      sizeEl.className = "mono";
      sizeEl.textContent = formatBytes(app.size || 0);
      meta.appendChild(sizeEl);

      if (app.version) {
        const verEl = document.createElement("span");
        verEl.textContent = `v${app.version}`;
        meta.appendChild(verEl);
      }

      if (app.isSplit) {
        const splitEl = document.createElement("span");
        splitEl.className = "split-tag";
        splitEl.textContent = "Split (.apks)";
        splitEl.title = `${app.splitCount} APK files bundled into one .apks archive`;
        meta.appendChild(splitEl);
      }

      info.append(nameEl, meta);
      main.appendChild(info);

      li.append(chk, main);
      frag.appendChild(li);
    }

    els.appsList.replaceChildren(frag);
  }

  function processNextAppInQueue() {
    if (state.appUploadRunning) return;
    const nextPkg = state.appUploadQueue.shift();
    if (!nextPkg) return;
    const bridge = getAndroidBridge();
    if (!bridge || typeof bridge.prepareAppForUpload !== "function") {
      state.appUploadQueue = [];
      return;
    }
    state.appUploadRunning = true;
    bridge.prepareAppForUpload(nextPkg);
  }

  function requestInstalledApps(includeSystem) {
    const bridge = getAndroidBridge();
    if (!bridge || typeof bridge.loadInstalledApps !== "function") return;
    state.appsLoading = true;
    state.appsLoadedIncludeSystem = Boolean(includeSystem);
    renderInstalledApps();
    bridge.loadInstalledApps(Boolean(includeSystem));
  }

  function setConnStatus(mode, text) {
    state.connState = mode || "connecting";
    els.connStatus.dataset.state = state.connState;
    const key =
      state.connState === "connected"
        ? "status_connected"
        : state.connState === "reconnecting"
          ? "status_reconnecting"
          : "status_connecting";
    els.connStatusText.textContent = text || t(key);
  }

  function renderNearbyHosts() {
    if (!els.nearbyHostsBlock || !els.nearbyHostsList) return;
    if (!isTauri) {
      els.nearbyHostsBlock.hidden = true;
      return;
    }
    if (els.nearbyRefreshBtn) {
      els.nearbyRefreshBtn.disabled = state.nearbyScanning;
      els.nearbyRefreshBtn.textContent = state.nearbyScanning ? t("scanning") : t("scan_again");
    }
    const hosts = state.nearbyHosts || [];
    if (hosts.length === 0) {
      els.nearbyHostsBlock.hidden = !state.nearbyScanning;
      els.nearbyHostsList.replaceChildren();
      return;
    }
    els.nearbyHostsBlock.hidden = false;
    const frag = document.createDocumentFragment();
    for (const h of hosts) {
      const li = document.createElement("li");
      const btn = document.createElement("button");
      btn.type = "button";
      btn.className = "nearby-item";

      const copy = document.createElement("span");
      copy.className = "nearby-item-copy";
      const strong = document.createElement("strong");
      strong.textContent = h.host_name || "SoftDrop Host";
      const sub = document.createElement("span");
      sub.className = "muted mono";
      sub.textContent = h.url;
      copy.append(strong, sub);

      const action = document.createElement("span");
      action.className = "btn btn-primary btn-xs";
      action.textContent = t("connect");

      btn.append(copy, action);
      btn.addEventListener("click", () => {
        if (els.nativeClientForm) els.nativeClientForm.hidden = false;
        if (els.nativeHostInput) els.nativeHostInput.value = h.url;
        if (els.nativePinInput) els.nativePinInput.focus();
      });
      li.appendChild(btn);
      frag.appendChild(li);
    }
    els.nearbyHostsList.replaceChildren(frag);
  }

  async function discoverNearbyHosts() {
    if (!isTauri || state.nearbyScanning) return;
    state.nearbyScanning = true;
    renderNearbyHosts();
    try {
      const hosts = await tauriInvoke("native_discover_hosts");
      state.nearbyHosts = Array.isArray(hosts) ? hosts : [];
    } catch {
      state.nearbyHosts = [];
    } finally {
      state.nearbyScanning = false;
      renderNearbyHosts();
    }
  }

  async function processPendingAndroidShares() {
    const bridge = getAndroidBridge();
    if (!bridge || typeof bridge.takePendingSharesJson !== "function") return;
    if (!state.peer) {
      // Peek by checking if anything queued later on enterWorkbench; show friendly reminder once
      return;
    }
    if (state.processingShares) return;
    let items = [];
    try {
      items = JSON.parse(bridge.takePendingSharesJson()) || [];
    } catch {
      return;
    }
    if (!Array.isArray(items) || items.length === 0) return;

    state.processingShares = true;
    const fileItems = items.filter((it) => it && it.kind === "file" && it.path);
    const textItems = items.filter((it) => it && it.kind === "text" && it.text);
    if (fileItems.length > 0) {
      showToast(t("toast_share_sending", { n: fileItems.length }));
    }

    try {
      for (const item of textItems) {
        try {
          const created = await apiJson("/api/clips", {
            method: "POST",
            body: JSON.stringify({ text: item.text }),
          });
          if (created && !state.clips.some((c) => c.id === created.id)) {
            state.clips.unshift(created);
            renderClips();
          }
          showToast(t("toast_share_sent_note"));
        } catch (err) {
          showToast(err.message, "error");
        }
      }

      for (const item of fileItems) {
        try {
          const created = await tauriInvoke("native_upload_local_path", {
            filePath: item.path,
            displayName: item.name || "shared_file",
            deleteAfter: Boolean(item.deleteAfter),
            iconDataUrl: null,
          });
          if (Array.isArray(created) && created.length > 0) {
            for (const f of created) {
              if (!state.files.some((x) => x.id === f.id)) state.files.unshift(f);
            }
            renderFiles();
            showToast(t("toast_sent_file", { name: item.name || created[0].name }));
          }
        } catch (err) {
          showToast(String(err), "error");
        }
      }
    } finally {
      state.processingShares = false;
    }
  }

  function maybeAutoDownloadIncomingFile(file) {
    if (!state.autoDownload || !file || !state.peer) return;
    if (file.sender === state.peer.name) return;

    if (!isTauri) {
      const a = document.createElement("a");
      a.href = `/api/files/${encodeURIComponent(file.id)}`;
      a.download = file.name;
      a.style.display = "none";
      document.body.appendChild(a);
      a.click();
      a.remove();
      return;
    }

    if (state.nativeSettings?.ask_every_time) return;
    if (state.nativeSettings?.platform === "android" && !getAndroidSavedFolder().uri) {
      return;
    }
    downloadNativeFile(file, null);
  }

  function handleWsEvent(msg) {
    if (!msg || !msg.type) return;
    switch (msg.type) {
      case "file_added":
        if (!state.files.some((f) => f.id === msg.file.id)) {
          state.files.unshift(msg.file);
          renderFiles();
          maybeAutoDownloadIncomingFile(msg.file);
        }
        break;
      case "file_updated": {
        const idx = state.files.findIndex((f) => f.id === msg.file.id);
        if (idx >= 0) {
          state.files[idx] = msg.file;
          renderFiles();
        }
        break;
      }
      case "file_deleted":
        state.files = state.files.filter((f) => f.id !== msg.id);
        state.selectedFileIds.delete(msg.id);
        renderFiles();
        break;
      case "files_cleared":
        state.files = [];
        state.selectedFileIds.clear();
        state.selectMode = false;
        renderFiles(true);
        break;
      case "upload_updated": {
        const enriched = { ...msg.upload, _localAt: Date.now() };
        const idx = state.serverUploads.findIndex((u) => u.id === enriched.id);
        if (idx >= 0) {
          state.serverUploads[idx] = enriched;
        } else {
          state.serverUploads.unshift(enriched);
        }
        renderServerUploads();
        break;
      }
      case "upload_removed": {
        const abortLocal = state.localUploadAborts.get(msg.id);
        if (typeof abortLocal === "function") {
          abortLocal();
        }
        state.serverUploads = state.serverUploads.filter((u) => u.id !== msg.id);
        renderServerUploads();
        break;
      }
      case "download_updated": {
        const idx = state.serverDownloads.findIndex((d) => d.id === msg.download.id);
        if (idx >= 0) {
          state.serverDownloads[idx] = msg.download;
        } else {
          state.serverDownloads.unshift(msg.download);
        }
        renderServerDownloads();
        break;
      }
      case "download_removed":
        state.serverDownloads = state.serverDownloads.filter((d) => d.id !== msg.id);
        renderServerDownloads();
        break;
      case "clip_added":
        if (!state.clips.some((c) => c.id === msg.clip.id)) {
          state.clips.unshift(msg.clip);
          renderClips();
        }
        break;
      case "clip_deleted":
        state.clips = state.clips.filter((c) => c.id !== msg.id);
        renderClips();
        break;
      case "peers_updated":
        state.peers = msg.peers;
        if (state.peer && !msg.peers.some((p) => p.id === state.peer.id)) {
          if (isTauri) {
            tauriInvoke("native_disconnect").catch(() => {});
            showModeChooser("This device was removed by the host.");
          } else {
            showPairGate("This device was removed by the host.");
          }
          break;
        }
        if (state.peer) {
          const selfMatch = msg.peers.find((p) => p.id === state.peer.id);
          if (selfMatch) {
            state.peer = { ...state.peer, name: selfMatch.name, avatar: selfMatch.avatar || null };
            updateSelfProfileUi();
          }
        }
        renderPeers();
        renderFiles();
        renderClips();
        break;
      case "pair_rotated":
        apiJson(pairInfoUrl("/api/pair-info"))
          .then((info) => {
            state.pairInfo = info;
            renderPairInfo();
          })
          .catch(() => {});
        break;
    }
  }

  function connectWs() {
    if (isTauri) {
      setConnStatus("connected");
      return;
    }

    if (state.ws) {
      state.ws.close();
      state.ws = null;
    }

    const proto = location.protocol === "https:" ? "wss:" : "ws:";
    const ws = new WebSocket(`${proto}//${location.host}/ws`);
    state.ws = ws;

    ws.addEventListener("open", () => {
      state.wsRetryMs = 1000;
      setConnStatus("connected");
      refreshAll().catch(() => {});
    });

    ws.addEventListener("message", (ev) => {
      try {
        handleWsEvent(JSON.parse(ev.data));
      } catch {
        // ignore malformed frames
      }
    });

    ws.addEventListener("close", () => {
      if (!state.peer) return;
      setConnStatus("reconnecting");
      const delay = state.wsRetryMs;
      state.wsRetryMs = Math.min(8000, state.wsRetryMs * 1.5);
      setTimeout(connectWs, delay);
    });
  }

  function setScanningUi(active) {
    state.isScanning = active;
    document.documentElement.classList.toggle("is-scanning", active);
    document.body.classList.toggle("is-scanning", active);
    if (els.qrScannerOverlay) els.qrScannerOverlay.hidden = !active;
  }

  function showModeChooser(alertMessage) {
    setBrandMenuOpen(false);
    closeAllDialogs();
    clearNativeTransferRows();
    syncAndroidHostKeepAlive(false);
    syncAndroidTransferService("", "", -2, true);
    state.peer = null;
    state.serverDownloads = [];
    renderServerDownloads();
    els.appShell.hidden = true;
    els.pairGate.hidden = true;
    if (els.modeChooser) {
      els.modeChooser.hidden = false;
      checkAndroidNetworkBanner();
      if (isTauri) discoverNearbyHosts();
      if (alertMessage) {
        els.modeAlert.textContent = alertMessage;
        els.modeAlert.hidden = false;
      } else {
        els.modeAlert.hidden = true;
      }
    }
  }

  function showPairGate(alertMessage) {
    setBrandMenuOpen(false);
    closeAllDialogs();
    state.peer = null;
    if (state.ws) {
      state.ws.close();
      state.ws = null;
    }
    if (els.modeChooser) els.modeChooser.hidden = true;
    els.appShell.hidden = true;
    els.pairGate.hidden = false;

    if (alertMessage) {
      els.pairGateAlert.textContent = alertMessage;
      els.pairGateAlert.hidden = false;
    } else {
      els.pairGateAlert.hidden = true;
    }
    els.pinInput.focus();
  }

  async function syncSavedProfileOnEnter() {
    if (!state.peer) return;
    const saved = loadStoredProfile();
    const needsName = saved.name && saved.name !== state.peer.name;
    const needsAvatar = saved.avatar && saved.avatar !== (state.peer.avatar || "");
    if (!needsName && !needsAvatar) return;

    try {
      const payload = {};
      if (needsName) payload.name = saved.name;
      if (needsAvatar) payload.avatar = saved.avatar;
      const updated = await apiJson("/api/device/profile", {
        method: "POST",
        body: JSON.stringify(payload),
      });
      if (updated) {
        state.peer = updated;
        updateSelfProfileUi();
      }
    } catch {
      // ignore if older host doesn't support /api/device/profile
    }
  }

  async function enterWorkbench(sessionData) {
    setBrandMenuOpen(false);
    closeAllDialogs();
    state.peer = sessionData.peer;
    state.hostName = sessionData.host_name;

    if (els.modeChooser) els.modeChooser.hidden = true;
    els.pairGate.hidden = true;
    els.appShell.hidden = false;
    updateSelfProfileUi();
    els.rotatePairBtn.hidden = !state.peer.is_host;
    if (els.topbarSwitchModeBtn) els.topbarSwitchModeBtn.hidden = !isTauri;
    if (els.topbarModeLabel) {
      els.topbarModeLabel.textContent = state.peer.is_host ? t("mode_host") : t("mode_client");
    }
    setActiveMobileTab("tab-files", false);

    try {
      await syncSavedProfileOnEnter();
      await loadMediaProxy();
      await refreshAll();
      await loadNativeSettings();
      connectWs();
      if (isTauri && state.peer.is_host) {
        syncAndroidHostKeepAlive(true);
        if (state.peers.length <= 1) {
          showToast(t("toast_host_ready"));
        }
      } else {
        syncAndroidHostKeepAlive(false);
      }
      processPendingAndroidShares();
    } catch {
      // Handled by apiJson
    }
  }

  function openSwitchModeConfirm() {
    const hasActive = state.activeTransfersCount > 0;
    if (els.switchModeActiveWarn) {
      els.switchModeActiveWarn.hidden = !hasActive;
    }
    if (els.switchModeConfirmBtn) {
      els.switchModeConfirmBtn.classList.toggle("btn-danger", hasActive);
      els.switchModeConfirmBtn.classList.toggle("btn-primary", !hasActive);
      els.switchModeConfirmBtn.textContent = hasActive ? t("cancel_and_switch") : t("switch_mode");
    }
    els.switchModeDialog.showModal();
  }

  function bindDialogBackdropClose(dialogEl) {
    if (!dialogEl) return;
    dialogEl.addEventListener("click", (ev) => {
      if (ev.target === dialogEl) dialogEl.close();
    });
  }

  function bindEvents() {
    // Brand popover menu
    if (els.brandMenuBtn) {
      els.brandMenuBtn.addEventListener("click", (ev) => {
        ev.stopPropagation();
        setSortMenuOpen(false);
        setBrandMenuOpen(els.brandMenu.hidden);
      });
    }

    document.addEventListener("click", (ev) => {
      if (els.brandMenu && !els.brandMenu.hidden) {
        if (!els.brandMenu.contains(ev.target) && !els.brandMenuBtn.contains(ev.target)) {
          setBrandMenuOpen(false);
        }
      }
      if (els.filesSortMenu && !els.filesSortMenu.hidden) {
        if (!els.filesSortMenu.contains(ev.target) && !els.filesSortBtn.contains(ev.target)) {
          setSortMenuOpen(false);
        }
      }
    });

    document.addEventListener("keydown", (ev) => {
      if (ev.key === "Escape") {
        if (els.brandMenu && !els.brandMenu.hidden) {
          setBrandMenuOpen(false);
        }
        if (els.filesSortMenu && !els.filesSortMenu.hidden) {
          setSortMenuOpen(false);
        }
        if (state.isScanning) {
          tauriInvoke("plugin:barcode-scanner|cancel").catch(() => {});
          setScanningUi(false);
        }
      }
    });

    if (els.menuProfileBtn) {
      els.menuProfileBtn.addEventListener("click", () => {
        setBrandMenuOpen(false);
        openProfileDialog();
      });
    }

    if (els.menuSettingsBtn) {
      els.menuSettingsBtn.addEventListener("click", async () => {
        setBrandMenuOpen(false);
        await loadNativeSettings();
        els.settingsDialog.showModal();
      });
    }

    if (els.langEnBtn) {
      els.langEnBtn.addEventListener("click", () => applyLanguage("en"));
    }
    if (els.langIdBtn) {
      els.langIdBtn.addEventListener("click", () => applyLanguage("id"));
    }

    // Header Pair & Switch Mode triggers + Mobile center Pair FAB
    if (els.desktopPairBtn) {
      els.desktopPairBtn.addEventListener("click", () => openPairDialog());
    }
    if (els.mobilePairFab) {
      els.mobilePairFab.addEventListener("click", () => openPairDialog());
    }
    if (els.topbarSwitchModeBtn) {
      els.topbarSwitchModeBtn.addEventListener("click", () => openSwitchModeConfirm());
    }

    // Device profile dialog
    if (els.profileCloseBtn) els.profileCloseBtn.addEventListener("click", () => els.profileDialog.close());
    if (els.profileCancelBtn) els.profileCancelBtn.addEventListener("click", () => els.profileDialog.close());
    if (els.profilePickPhotoBtn && els.profilePhotoInput) {
      els.profilePickPhotoBtn.addEventListener("click", () => els.profilePhotoInput.click());
      els.profilePhotoInput.addEventListener("change", async () => {
        const file = els.profilePhotoInput.files?.[0];
        els.profilePhotoInput.value = "";
        if (!file) return;
        try {
          const dataUrl = await resizeAvatarFile(file);
          state.draftAvatar = dataUrl;
          state.draftClearAvatar = false;
          renderAvatarInto(
            els.profileAvatarPreview,
            els.profileNameInput?.value || state.peer?.name || "D",
            dataUrl
          );
          if (els.profileRemovePhotoBtn) els.profileRemovePhotoBtn.hidden = false;
        } catch (err) {
          showToast(err.message || t("toast_photo_err"), "error");
        }
      });
    }
    if (els.profileRemovePhotoBtn) {
      els.profileRemovePhotoBtn.addEventListener("click", () => {
        state.draftAvatar = "";
        state.draftClearAvatar = true;
        renderAvatarInto(
          els.profileAvatarPreview,
          els.profileNameInput?.value || state.peer?.name || "D",
          ""
        );
        els.profileRemovePhotoBtn.hidden = true;
      });
    }
    if (els.profileNameInput) {
      els.profileNameInput.addEventListener("input", () => {
        if (!state.draftAvatar) {
          renderAvatarInto(els.profileAvatarPreview, els.profileNameInput.value || "D", "");
        }
      });
    }
    if (els.profileForm) {
      els.profileForm.addEventListener("submit", async (ev) => {
        ev.preventDefault();
        const name = (els.profileNameInput?.value || "").trim();
        if (!name) return;
        if (els.profileSaveBtn) els.profileSaveBtn.disabled = true;
        try {
          const body = { name };
          if (state.draftClearAvatar) {
            body.clear_avatar = true;
          } else if (state.draftAvatar) {
            body.avatar = state.draftAvatar;
          }
          const updated = await apiJson("/api/device/profile", {
            method: "POST",
            body: JSON.stringify(body),
          });
          state.peer = updated;
          try {
            localStorage.setItem("softdrop_device_name", updated.name);
            if (updated.avatar) {
              localStorage.setItem("softdrop_avatar", updated.avatar);
            } else {
              localStorage.removeItem("softdrop_avatar");
            }
          } catch {
            // ignore storage errors
          }
          updateSelfProfileUi();
          renderPeers();
          renderFiles(true);
          renderClips();
          els.profileDialog.close();
          showToast(t("toast_profile_saved"));
        } catch (err) {
          showToast(err.message, "error");
        } finally {
          if (els.profileSaveBtn) els.profileSaveBtn.disabled = false;
        }
      });
    }

    // Modal close buttons & backdrop clicks
    if (els.pairCloseBtn) els.pairCloseBtn.addEventListener("click", () => els.pairDialog.close());
    if (els.settingsCloseBtn) els.settingsCloseBtn.addEventListener("click", () => els.settingsDialog.close());
    if (els.switchModeCloseBtn) els.switchModeCloseBtn.addEventListener("click", () => els.switchModeDialog.close());
    if (els.switchModeCancelBtn) els.switchModeCancelBtn.addEventListener("click", () => els.switchModeDialog.close());
    bindDialogBackdropClose(els.pairDialog);
    bindDialogBackdropClose(els.profileDialog);
    bindDialogBackdropClose(els.settingsDialog);
    bindDialogBackdropClose(els.clearFilesDialog);
    bindDialogBackdropClose(els.switchModeDialog);
    bindDialogBackdropClose(els.appsDialog);
    bindDialogBackdropClose(els.previewDialog);

    if (els.clearFilesCloseBtn) els.clearFilesCloseBtn.addEventListener("click", () => els.clearFilesDialog.close());
    if (els.clearFilesCancelBtn) els.clearFilesCancelBtn.addEventListener("click", () => els.clearFilesDialog.close());
    if (els.clearFilesConfirmBtn) {
      els.clearFilesConfirmBtn.addEventListener("click", async () => {
        els.clearFilesConfirmBtn.disabled = true;
        try {
          await apiJson("/api/files", { method: "DELETE" });
          state.files = [];
          state.selectedFileIds.clear();
          state.selectMode = false;
          renderFiles(true);
          els.clearFilesDialog.close();
          showToast(t("toast_files_cleared"));
        } catch (err) {
          showToast(err.message, "error");
        } finally {
          els.clearFilesConfirmBtn.disabled = false;
        }
      });
    }

    if (els.filesSearch) {
      els.filesSearch.addEventListener("input", () => {
        state.fileSearchQuery = els.filesSearch.value || "";
        renderFiles(true);
      });
    }

    if (els.filesClearAllBtn) {
      els.filesClearAllBtn.addEventListener("click", () => {
        if (state.files.length === 0 || !els.clearFilesDialog) return;
        els.clearFilesDialog.showModal();
      });
    }

    if (els.aboutGithubLink) {
      els.aboutGithubLink.addEventListener("click", (ev) => {
        const href = els.aboutGithubLink.getAttribute("href");
        if (!href) return;
        const bridge = getAndroidBridge();
        if (bridge && typeof bridge.openExternalUrl === "function") {
          ev.preventDefault();
          bridge.openExternalUrl(href);
          return;
        }
        if (isTauri) {
          ev.preventDefault();
          tauriInvoke("native_open_url", { url: href }).catch(() => {
            window.open(href, "_blank", "noopener,noreferrer");
          });
        }
      });
    }

    if (els.nearbyRefreshBtn) {
      els.nearbyRefreshBtn.addEventListener("click", () => discoverNearbyHosts());
    }

    if (els.autoDownloadToggle) {
      els.autoDownloadToggle.checked = Boolean(state.autoDownload);
      els.autoDownloadToggle.addEventListener("change", () => {
        state.autoDownload = Boolean(els.autoDownloadToggle.checked);
        try {
          localStorage.setItem("softdrop_auto_download", state.autoDownload ? "1" : "0");
        } catch {
          // ignore
        }
        if (state.autoDownload) {
          if (
            isTauri &&
            (state.nativeSettings?.ask_every_time ||
              (state.nativeSettings?.platform === "android" && !getAndroidSavedFolder().uri))
          ) {
            showToast(t("toast_auto_dl_need_folder"));
          } else {
            showToast(t("toast_auto_dl_on"));
          }
        } else {
          showToast(t("toast_auto_dl_off"));
        }
      });
    }

    window.__softdropSharedIncoming = () => {
      if (state.peer) {
        processPendingAndroidShares();
      } else {
        showToast(t("toast_share_queued"));
      }
    };

    if (els.appsCloseBtn) els.appsCloseBtn.addEventListener("click", () => els.appsDialog.close());

    if (els.sendFolderBtn) {
      els.sendFolderBtn.addEventListener("click", async () => {
        if (!isTauri) return;
        els.sendFolderBtn.disabled = true;
        showToast(t("packing_folder"));
        try {
          const created = await tauriInvoke("native_pick_and_upload_folder");
          if (Array.isArray(created) && created.length > 0) {
            for (const item of created) {
              if (!state.files.some((f) => f.id === item.id)) {
                state.files.unshift(item);
              }
            }
            renderFiles();
            showToast(t("toast_sent_file", { name: created[0].name }));
          }
        } catch (err) {
          showToast(String(err), "error");
        } finally {
          els.sendFolderBtn.disabled = false;
        }
      });
    }

    if (els.sendAppsBtn) {
      els.sendAppsBtn.addEventListener("click", () => {
        if (!els.appsDialog) return;
        state.selectedAppPackages.clear();
        const includeSystem = Boolean(els.appsShowSystem?.checked);
        els.appsDialog.showModal();
        if (state.appsLoadedIncludeSystem !== includeSystem || state.installedApps.length === 0) {
          requestInstalledApps(includeSystem);
        } else {
          renderInstalledApps();
        }
      });
    }

    if (els.appsSearch) {
      els.appsSearch.addEventListener("input", () => renderInstalledApps());
    }

    if (els.appsShowSystem) {
      els.appsShowSystem.addEventListener("change", () => {
        requestInstalledApps(Boolean(els.appsShowSystem.checked));
      });
    }

    if (els.appsSendSelectedBtn) {
      els.appsSendSelectedBtn.addEventListener("click", () => {
        const selected = Array.from(state.selectedAppPackages);
        if (selected.length === 0) return;
        state.selectedAppPackages.clear();
        if (els.appsDialog && els.appsDialog.open) els.appsDialog.close();
        state.appUploadQueue.push(...selected);
        showToast(
          selected.length === 1
            ? "Preparing app..."
            : `Preparing ${selected.length} apps to send...`
        );
        processNextAppInQueue();
      });
    }

    window.__softdropAppsLoaded = (payload) => {
      state.appsLoading = false;
      if (payload && payload.error) {
        state.installedApps = [];
        showToast(payload.error, "error");
      } else {
        state.installedApps = Array.isArray(payload?.apps) ? payload.apps : [];
      }
      renderInstalledApps();
    };

    window.__softdropAppPrepared = async (payload) => {
      if (!payload || payload.error || !payload.path) {
        showToast(payload?.error || "Could not prepare APK for upload", "error");
        state.appUploadRunning = false;
        processNextAppInQueue();
        return;
      }

      const bridge = getAndroidBridge();
      if (bridge && typeof bridge.updateTransferNotification === "function") {
        try {
          bridge.updateTransferNotification(
            Math.max(1, state.activeTransfersCount + 1),
            `Sending ${payload.name}`,
            "Starting upload...",
            -1
          );
        } catch {
          // ignore
        }
      }

      try {
        const created = await tauriInvoke("native_upload_local_path", {
          filePath: payload.path,
          displayName: payload.name,
          deleteAfter: Boolean(payload.deleteAfter),
          iconDataUrl: payload.icon || null,
        });
        if (Array.isArray(created) && created.length > 0) {
          for (const item of created) {
            const idx = state.files.findIndex((f) => f.id === item.id);
            if (idx >= 0) {
              state.files[idx] = item;
            } else {
              state.files.unshift(item);
            }
          }
          renderFiles();
          showToast(`Sent ${payload.name}`);
        }
      } catch (err) {
        showToast(String(err), "error");
      } finally {
        state.appUploadRunning = false;
        syncAndroidTransferService("", "", -2, true);
        processNextAppInQueue();
      }
    };

    // Files sort popover & multi-select controls
    if (els.filesSortBtn) {
      els.filesSortBtn.addEventListener("click", (ev) => {
        ev.stopPropagation();
        setBrandMenuOpen(false);
        setSortMenuOpen(els.filesSortMenu.hidden);
      });
    }

    if (els.sortOptions) {
      els.sortOptions.forEach((btn) => {
        btn.addEventListener("click", () => {
          state.sortBy = btn.dataset.sort || "newest";
          updateSortUi();
          setSortMenuOpen(false);
          renderFiles(true);
        });
      });
    }

    if (els.filesSelectBtn) {
      els.filesSelectBtn.addEventListener("click", () => {
        state.selectMode = !state.selectMode;
        if (!state.selectMode) state.selectedFileIds.clear();
        renderFiles(true);
      });
    }

    if (els.selectionDoneBtn) {
      els.selectionDoneBtn.addEventListener("click", () => {
        state.selectMode = false;
        state.selectedFileIds.clear();
        renderFiles(true);
      });
    }

    if (els.selectionSelectAll) {
      els.selectionSelectAll.addEventListener("click", () => {
        const visible = getVisibleFiles();
        const allSelected = visible.length > 0 && state.selectedFileIds.size === visible.length;
        if (allSelected) {
          state.selectedFileIds.clear();
        } else {
          for (const f of visible) state.selectedFileIds.add(f.id);
        }
        renderFiles(true);
      });
    }

    if (els.selectionDownloadBtn) {
      els.selectionDownloadBtn.addEventListener("click", () => downloadSelectedFiles());
    }

    if (els.selectionRemoveBtn) {
      els.selectionRemoveBtn.addEventListener("click", () => removeSelectedFiles());
    }

    // Transfer tuning presets & segmented controls
    if (els.presetBtns) {
      els.presetBtns.forEach((btn) => {
        btn.addEventListener("click", () => {
          const preset = TRANSFER_PRESETS[btn.dataset.preset];
          if (preset) {
            saveTransferConfig(preset);
            showToast(t("toast_preset", { name: btn.textContent }));
          }
        });
      });
    }

    if (els.segBtns) {
      els.segBtns.forEach((btn) => {
        btn.addEventListener("click", () => {
          const key = btn.dataset.cfg;
          const val = Number(btn.dataset.val);
          if (!key || !Number.isFinite(val)) return;
          saveTransferConfig({
            ...state.transferConfig,
            preset: "custom",
            [key]: val,
          });
        });
      });
    }

    if (els.switchModeConfirmBtn) {
      els.switchModeConfirmBtn.addEventListener("click", async () => {
        els.switchModeDialog.close();
        if (isTauri) {
          await tauriInvoke("native_disconnect").catch(() => {});
          showModeChooser("");
        }
      });
    }

    // Browser PIN form
    els.pinInput.addEventListener("input", () => {
      els.pinInput.value = formatPin(els.pinInput.value);
    });

    els.pinForm.addEventListener("submit", async (ev) => {
      ev.preventDefault();
      const digits = els.pinInput.value.replace(/\D/g, "");
      if (digits.length !== 6) {
        els.pairGateAlert.textContent = "Enter all 6 digits from the host screen.";
        els.pairGateAlert.hidden = false;
        return;
      }

      els.pinSubmit.disabled = true;
      els.pairGateAlert.hidden = true;
      try {
        const res = await fetch("/api/pair/pin", {
          method: "POST",
          credentials: "same-origin",
          headers: { "Content-Type": "application/json" },
          body: JSON.stringify({
            pin: digits,
            device_name: els.pinDeviceName.value.trim() || null,
          }),
        });
        const data = await res.json().catch(() => ({}));
        if (!res.ok) {
          els.pairGateAlert.textContent = data.error || "Could not pair device.";
          els.pairGateAlert.hidden = false;
          return;
        }
        els.pinInput.value = "";
        await enterWorkbench(data);
      } catch {
        els.pairGateAlert.textContent = "Could not reach the host. Check that both devices use the same Wi-Fi.";
        els.pairGateAlert.hidden = false;
      } finally {
        els.pinSubmit.disabled = false;
      }
    });

    // Native Tauri mode chooser events
    if (els.startHostBtn) {
      els.startHostBtn.addEventListener("click", async () => {
        els.startHostBtn.disabled = true;
        els.modeAlert.hidden = true;
        try {
          const data = await tauriInvoke("native_enter_host_mode");
          await enterWorkbench(data);
        } catch (err) {
          els.modeAlert.textContent = String(err);
          els.modeAlert.hidden = false;
        } finally {
          els.startHostBtn.disabled = false;
        }
      });
    }

    if (els.qrCancelBtn) {
      els.qrCancelBtn.addEventListener("click", () => {
        tauriInvoke("plugin:barcode-scanner|cancel").catch(() => {});
        setScanningUi(false);
      });
    }

    if (els.scanQrBtn) {
      els.scanQrBtn.addEventListener("click", async () => {
        els.scanQrBtn.disabled = true;
        els.modeAlert.hidden = true;
        try {
          let perm = await tauriInvoke("plugin:barcode-scanner|check_permissions");
          if (!perm || perm.camera !== "granted") {
            perm = await tauriInvoke("plugin:barcode-scanner|request_permissions");
          }
          if (!perm || perm.camera !== "granted") {
            els.modeAlert.textContent =
              "Camera permission is required to scan QR codes. Allow camera access in Android Settings or connect with address and PIN.";
            els.modeAlert.hidden = false;
            return;
          }

          setScanningUi(true);
          const scanned = await tauriInvoke("plugin:barcode-scanner|scan", {
            windowed: true,
            formats: ["QR_CODE"],
            cameraDirection: "back",
          });
          setScanningUi(false);

          const content =
            scanned && typeof scanned.content === "string"
              ? scanned.content.trim()
              : "";
          if (!content) return;

          if (content.includes("/pair?t=")) {
            const data = await tauriInvoke("native_connect_pair_url", { pairUrl: content });
            await enterWorkbench(data);
          } else {
            els.nativeClientForm.hidden = false;
            els.nativeHostInput.value = content;
            els.modeAlert.textContent = "QR scanned. Enter the 6-digit PIN to finish pairing.";
            els.modeAlert.hidden = false;
          }
        } catch (err) {
          setScanningUi(false);
          const msg = String(err);
          if (!msg.toLowerCase().includes("cancel")) {
            els.modeAlert.textContent = msg;
            els.modeAlert.hidden = false;
          }
        } finally {
          setScanningUi(false);
          els.scanQrBtn.disabled = false;
        }
      });
    }

    if (els.showClientBtn) {
      els.showClientBtn.addEventListener("click", () => {
        els.nativeClientForm.hidden = !els.nativeClientForm.hidden;
        if (!els.nativeClientForm.hidden) {
          const lastHost = localStorage.getItem("softdrop_last_host");
          if (lastHost && !els.nativeHostInput.value) {
            els.nativeHostInput.value = lastHost;
          }
          els.nativeHostInput.focus();
        }
      });
    }

    if (els.nativePinInput) {
      els.nativePinInput.addEventListener("input", () => {
        els.nativePinInput.value = formatPin(els.nativePinInput.value);
      });
    }

    if (els.nativeClientForm) {
      els.nativeClientForm.addEventListener("submit", async (ev) => {
        ev.preventDefault();
        const raw = els.nativeHostInput.value.trim();
        if (!raw) {
          els.modeAlert.textContent = "Enter the host IP address or paste a QR pair link.";
          els.modeAlert.hidden = false;
          return;
        }

        els.nativeConnectSubmit.disabled = true;
        els.modeAlert.hidden = true;
        try {
          let data;
          if (raw.includes("/pair?t=")) {
            data = await tauriInvoke("native_connect_pair_url", { pairUrl: raw });
          } else {
            const digits = els.nativePinInput.value.replace(/\D/g, "");
            if (digits.length !== 6) {
              els.modeAlert.textContent = "Enter the 6-digit PIN shown on the host screen.";
              els.modeAlert.hidden = false;
              return;
            }
            localStorage.setItem("softdrop_last_host", raw);
            data = await tauriInvoke("native_connect_pin", {
              address: raw,
              pin: digits,
              deviceName: null,
            });
          }
          els.nativePinInput.value = "";
          await enterWorkbench(data);
        } catch (err) {
          els.modeAlert.textContent = String(err);
          els.modeAlert.hidden = false;
        } finally {
          els.nativeConnectSubmit.disabled = false;
        }
      });
    }

    // Settings actions
    if (els.askEveryTimeToggle) {
      els.askEveryTimeToggle.addEventListener("change", async () => {
        if (!isTauri) return;
        const ask = els.askEveryTimeToggle.checked;
        try {
          const updated = await tauriInvoke("native_set_save_preferences", {
            saveDir: null,
            askEveryTime: ask,
          });
          renderNativeSettings(updated);
          showToast(ask ? "Will ask where to save each download" : "Downloads will save to default folder");
        } catch (err) {
          els.askEveryTimeToggle.checked = !ask;
          showToast(String(err), "error");
        }
      });
    }

    window.__softdropFolderPicked = async (res) => {
      if (els.changeFolderBtn) els.changeFolderBtn.disabled = false;
      if (!res) return;
      if (res.error) {
        showToast(res.error, "error");
        return;
      }
      if (!res.uri) return;
      try {
        const updated = await tauriInvoke("native_set_save_preferences", {
          saveDir: null,
          askEveryTime: false,
        });
        renderNativeSettings(updated);
      } catch {
        await loadNativeSettings();
      }
      showToast(`Default folder set to ${res.label || "selected folder"}`);
    };

    if (els.changeFolderBtn) {
      els.changeFolderBtn.addEventListener("click", async () => {
        const bridge = getAndroidBridge();
        if (bridge && typeof bridge.pickFolder === "function") {
          els.changeFolderBtn.disabled = true;
          try {
            bridge.pickFolder();
          } catch (err) {
            els.changeFolderBtn.disabled = false;
            showToast(String(err), "error");
          }
          return;
        }

        els.changeFolderBtn.disabled = true;
        try {
          const next = await tauriInvoke("native_choose_save_folder");
          if (next) {
            await loadNativeSettings();
            showToast("Save folder updated");
          }
        } catch (err) {
          showToast(String(err), "error");
        } finally {
          els.changeFolderBtn.disabled = false;
        }
      });
    }

    if (els.resetFolderBtn) {
      els.resetFolderBtn.addEventListener("click", async () => {
        const bridge = getAndroidBridge();
        if (bridge && typeof bridge.clearSavedFolder === "function") {
          bridge.clearSavedFolder();
        }
        try {
          const updated = await tauriInvoke("native_set_save_preferences", {
            saveDir: null,
            askEveryTime: true,
          });
          renderNativeSettings(updated);
          showToast("Default folder cleared");
        } catch (err) {
          showToast(String(err), "error");
        }
      });
    }

    if (els.settingsRenameBtn) {
      els.settingsRenameBtn.addEventListener("click", () => {
        if (!state.peer) return;
        els.settingsDialog.close();
        openProfileDialog();
      });
    }

    // File selection & dropzone
    if (els.chooseFilesBtn) {
      els.chooseFilesBtn.addEventListener("click", () => triggerFilePicker());
    }

    els.fileInput.addEventListener("change", () => {
      uploadFileList(els.fileInput.files);
      els.fileInput.value = "";
    });

    els.dropzone.addEventListener("click", () => triggerFilePicker());
    els.dropzone.addEventListener("keydown", (ev) => {
      if (ev.key === "Enter" || ev.key === " ") {
        ev.preventDefault();
        triggerFilePicker();
      }
    });

    // Full-window drag and drop
    window.addEventListener("dragenter", (ev) => {
      if (!state.peer || !ev.dataTransfer?.types?.includes("Files")) return;
      ev.preventDefault();
      state.dragDepth += 1;
      els.dropOverlay.classList.add("is-visible");
      els.dropzone.classList.add("is-dragover");
    });

    window.addEventListener("dragover", (ev) => {
      if (!state.peer || !ev.dataTransfer?.types?.includes("Files")) return;
      ev.preventDefault();
    });

    window.addEventListener("dragleave", (ev) => {
      if (!state.peer) return;
      ev.preventDefault();
      state.dragDepth = Math.max(0, state.dragDepth - 1);
      if (state.dragDepth === 0) {
        els.dropOverlay.classList.remove("is-visible");
        els.dropzone.classList.remove("is-dragover");
      }
    });

    window.addEventListener("drop", (ev) => {
      if (!state.peer) return;
      ev.preventDefault();
      state.dragDepth = 0;
      els.dropOverlay.classList.remove("is-visible");
      els.dropzone.classList.remove("is-dragover");
      if (ev.dataTransfer?.files?.length) {
        uploadFileList(ev.dataTransfer.files);
      }
    });

    // Paste image to upload directly
    window.addEventListener("paste", (ev) => {
      if (!state.peer) return;
      const items = ev.clipboardData?.items;
      if (!items) return;
      const pastedFiles = [];
      for (const item of items) {
        if (item.kind === "file") {
          const f = item.getAsFile();
          if (f) pastedFiles.push(f);
        }
      }
      if (pastedFiles.length > 0) {
        ev.preventDefault();
        uploadFileList(pastedFiles);
      }
    });

    // Clipboard form
    els.clipForm.addEventListener("submit", async (ev) => {
      ev.preventDefault();
      const text = els.clipInput.value.trim();
      if (!text) return;
      els.clipSubmit.disabled = true;
      try {
        const created = await apiJson("/api/clips", {
          method: "POST",
          body: JSON.stringify({ text }),
        });
        els.clipInput.value = "";
        if (!state.clips.some((c) => c.id === created.id)) {
          state.clips.unshift(created);
          renderClips();
        }
      } catch (err) {
        showToast(err.message, "error");
      } finally {
        els.clipSubmit.disabled = false;
      }
    });

    els.clipInput.addEventListener("keydown", (ev) => {
      if ((ev.ctrlKey || ev.metaKey) && ev.key === "Enter") {
        ev.preventDefault();
        els.clipForm.requestSubmit();
      }
    });

    // Pair dialog actions
    els.copyUrlBtn.addEventListener("click", () => {
      if (state.pairInfo) copyText(state.pairInfo.lan_url, els.copyUrlBtn);
    });
    els.copyPinBtn.addEventListener("click", () => {
      if (state.pairInfo) copyText(state.pairInfo.pin, els.copyPinBtn);
    });
    els.rotatePairBtn.addEventListener("click", async () => {
      els.rotatePairBtn.disabled = true;
      try {
        state.pairInfo = await apiJson(pairInfoUrl("/api/pair/rotate"), { method: "POST" });
        renderPairInfo();
        showToast(t("toast_new_code"));
      } catch (err) {
        showToast(err.message, "error");
      } finally {
        els.rotatePairBtn.disabled = false;
      }
    });

    if (els.refreshNetsBtn) {
      els.refreshNetsBtn.addEventListener("click", async () => {
        els.refreshNetsBtn.disabled = true;
        try {
          state.pairInfo = await apiJson(pairInfoUrl("/api/pair-info"));
          if (state.pairInfo?.selected_ip) state.selectedIp = state.pairInfo.selected_ip;
          renderPairInfo();
          showToast(t("toast_nets_refreshed"));
        } catch (err) {
          showToast(err.message, "error");
        } finally {
          els.refreshNetsBtn.disabled = false;
        }
      });
    }

    if (els.netPicker) {
      els.netPicker.addEventListener(
        "wheel",
        (ev) => {
          if (Math.abs(ev.deltaY) > Math.abs(ev.deltaX)) {
            els.netPicker.scrollLeft += ev.deltaY;
            ev.preventDefault();
          }
        },
        { passive: false }
      );
    }

    if (els.connectHostForm) {
      els.connectHostForm.addEventListener("submit", (ev) => {
        ev.preventDefault();
        const raw = els.connectHostInput.value.trim();
        if (!raw) return;
        if (isTauri) {
          els.pairDialog.close();
          tauriInvoke("native_disconnect").catch(() => {});
          showModeChooser("");
          els.nativeClientForm.hidden = false;
          els.nativeHostInput.value = raw;
          els.nativePinInput.focus();
          return;
        }
        const target = /^https?:\/\//i.test(raw) ? raw : `http://${raw}`;
        try {
          const parsed = new URL(target);
          if (parsed.protocol !== "http:" && parsed.protocol !== "https:") {
            throw new Error("Invalid protocol");
          }
          window.location.href = parsed.toString();
        } catch {
          showToast("Enter a valid address like 192.168.1.17:5331", "error");
        }
      });
    }

    // Android Wi-Fi & Hotspot quick system panel helpers
    const openWifiPanel = () => {
      const bridge = getAndroidBridge();
      if (bridge && typeof bridge.openWifiPanel === "function") {
        bridge.openWifiPanel();
      }
    };
    const openHotspotSettings = () => {
      const bridge = getAndroidBridge();
      if (bridge && typeof bridge.openHotspotSettings === "function") {
        bridge.openHotspotSettings();
      }
    };
    if (els.modeOpenWifiBtn) els.modeOpenWifiBtn.addEventListener("click", openWifiPanel);
    if (els.modeOpenHotspotBtn) els.modeOpenHotspotBtn.addEventListener("click", openHotspotSettings);
    if (els.pairOpenWifiBtn) els.pairOpenWifiBtn.addEventListener("click", openWifiPanel);
    if (els.pairOpenHotspotBtn) els.pairOpenHotspotBtn.addEventListener("click", openHotspotSettings);

    window.__softdropNetworkResumed = () => {
      checkAndroidNetworkBanner();
      if (isTauri && els.modeChooser && !els.modeChooser.hidden) {
        discoverNearbyHosts();
      }
      if (state.peer && els.pairDialog && els.pairDialog.open) {
        apiJson(pairInfoUrl("/api/pair-info"))
          .then((info) => {
            state.pairInfo = info;
            if (info?.selected_ip) state.selectedIp = info.selected_ip;
            renderPairInfo();
            checkAndroidNetworkBanner();
          })
          .catch(() => {});
      }
    };

    // Mobile bottom tabs & smooth horizontal swipe pager (Files <-> Clipboard)
    els.mobileTabs.forEach((tab) => {
      tab.addEventListener("click", () => {
        setActiveMobileTab(tab.dataset.target, true);
      });
    });

    if (els.workbench) {
      let swipeRaf = 0;
      els.workbench.addEventListener(
        "scroll",
        () => {
          if (window.innerWidth >= 920) return;
          if (swipeRaf) return;
          swipeRaf = requestAnimationFrame(() => {
            swipeRaf = 0;
            const w = els.workbench.clientWidth || 1;
            const idx = Math.round(els.workbench.scrollLeft / w);
            const targetId = idx >= 1 ? "tab-clipboard" : "tab-files";
            els.mobileTabs.forEach((tab) => {
              tab.classList.toggle("is-active", tab.dataset.target === targetId);
            });
            els.panes.forEach((p) => {
              p.classList.toggle("is-active", p.id === targetId);
            });
            setPairFabTucked(false);
          });
        },
        { passive: true }
      );
    }

    // Dock & Tuck: keep bottom bar anchored, only tuck the raised Pair FAB flush when scrolling down
    window.addEventListener(
      "scroll",
      () => {
        if (window.innerWidth >= 920 || !els.mobilePairFab) return;
        const y = window.scrollY || window.pageYOffset || 0;
        const delta = y - state.lastScrollY;
        if (y < 24) {
          setPairFabTucked(false);
          state.lastScrollY = y;
        } else if (delta > 14 && y > 40) {
          setPairFabTucked(true);
          state.lastScrollY = y;
        } else if (delta < -8) {
          setPairFabTucked(false);
          state.lastScrollY = y;
        }
      },
      { passive: true }
    );

    if (els.clipInput) {
      els.clipInput.addEventListener("focus", () => {
        if (window.innerWidth < 920) setMobileNavKbHidden(true);
      });
      els.clipInput.addEventListener("blur", () => {
        if (window.innerWidth < 920) setMobileNavKbHidden(false);
      });
    }

    // Preview dialog
    els.previewDownload.addEventListener("click", (ev) => {
      if (!isTauri) return;
      ev.preventDefault();
      if (state.previewFile) {
        downloadNativeFile(state.previewFile, els.previewDownload);
      }
    });
    els.previewClose.addEventListener("click", () => els.previewDialog.close());
    els.previewDialog.addEventListener("close", () => {
      stopPreviewMedia();
      state.previewFile = null;
      els.previewBody.replaceChildren();
    });

    // Warn before accidental refresh/close during active transfers
    window.addEventListener("beforeunload", (ev) => {
      if (state.activeTransfersCount > 0) {
        ev.preventDefault();
        ev.returnValue = "";
      }
    });

    // Refresh relative timestamps & paused upload states once every 10s
    setInterval(() => {
      if (state.peer) {
        refreshFileTimestamps();
        renderServerUploads();
        renderClips();
      }
    }, 10000);
  }

  async function boot() {
    initTheme();
    applyLanguage(state.lang);
    bindEvents();

    if (isTauri) {
      await tauriListen("softdrop-ws", (ev) => handleWsEvent(ev.payload));
      await tauriListen("softdrop-ws-status", (ev) => {
        const s = ev.payload?.state;
        if (s === "connected") {
          setConnStatus("connected");
          if (state.peer) refreshAll().catch(() => {});
        } else if (s === "reconnecting") {
          setConnStatus("reconnecting");
        }
      });
      await tauriListen("native-transfer-progress", (ev) =>
        handleNativeTransferProgress(ev.payload)
      );
      await loadMediaProxy();
      await loadNativeSettings();
      showModeChooser("");
      return;
    }

    const params = new URLSearchParams(location.search);
    const pairError = params.get("pair_error");
    if (pairError) {
      history.replaceState({}, "", "/");
    }

    try {
      const res = await fetch("/api/session", { credentials: "same-origin" });
      const data = await res.json();
      if (data.paired) {
        await enterWorkbench(data);
      } else {
        showPairGate(
          pairError === "expired"
            ? "That QR link has expired. Scan the latest QR code or enter the 6-digit PIN."
            : ""
        );
      }
    } catch {
      showPairGate("Could not reach SoftDrop host.");
    }
  }

  boot();
})();
