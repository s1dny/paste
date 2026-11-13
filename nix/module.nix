# paste as a systemd unit. It keeps nothing on disk.
{
  config,
  lib,
  ...
}:
let
  cfg = config.services.paste;
in
{
  options.services.paste = {
    enable = lib.mkEnableOption "paste";
    package = lib.mkOption { type = lib.types.package; };
    port = lib.mkOption {
      type = lib.types.port;
      default = 3070;
    };
    slice = lib.mkOption {
      type = lib.types.str;
      default = "system.slice";
    };
  };

  config = lib.mkIf cfg.enable {
    systemd.services.paste = {
      description = "paste";
      after = [ "network-online.target" ];
      wants = [ "network-online.target" ];
      wantedBy = [ "multi-user.target" ];
      environment.PORT = toString cfg.port;
      serviceConfig = {
        ExecStart = lib.getExe cfg.package;
        WorkingDirectory = "${cfg.package}/share/paste";
        DynamicUser = true;
        ProtectSystem = "strict";
        ProtectHome = true;
        PrivateTmp = true;
        PrivateDevices = true;
        NoNewPrivileges = true;
        RestrictAddressFamilies = [
          "AF_INET"
          "AF_INET6"
        ];
        CapabilityBoundingSet = "";
        SystemCallFilter = [ "@system-service" ];
        MemoryMax = "256M";
        Slice = cfg.slice;
        Restart = "always";
        RestartSec = "2s";
      };
    };
  };
}
