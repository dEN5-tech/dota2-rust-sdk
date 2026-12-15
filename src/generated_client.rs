// Auto-generated from Dota 2 client.dll g_pScriptVM introspection.
#![allow(non_snake_case, non_upper_case_globals, dead_code, unused_imports)]

use crate::entity::Entity;
use crate::math::Vec3;

pub mod raw {
    #[link(wasm_import_module = "dota")]
    extern "C" {
        pub fn dota_cm_CBodyComponent_AddVelocity(ent_id: i32, arg1_x: f32, arg1_y: f32, arg1_z: f32, arg2_x: f32, arg2_y: f32, arg2_z: f32);
        pub fn dota_cm_CBodyComponent_DetachFromParent(ent_id: i32);
        pub fn dota_cm_CBodyComponent_IsAttachedToParent(ent_id: i32) -> i32;
        pub fn dota_cm_CBodyComponent_SetAngularVelocity(ent_id: i32, arg1_x: f32, arg1_y: f32, arg1_z: f32);
        pub fn dota_cm_CBodyComponent_SetVelocity(ent_id: i32, arg1_x: f32, arg1_y: f32, arg1_z: f32);
        pub fn dota_cm_CDOTAGameManager_GetHeroIDByName(ent_id: i32, arg1_ptr: *const u8, arg1_len: usize) -> i32;
        pub fn dota_cm_CDOTAGameRules_GetCustomGameDifficulty(ent_id: i32) -> i32;
        pub fn dota_cm_CDOTAGameRules_GetDOTATime(ent_id: i32, arg1: i32, arg2: i32) -> f32;
        pub fn dota_cm_CDOTAGameRules_GetDifficulty(ent_id: i32) -> i32;
        pub fn dota_cm_CDOTAGameRules_GetGameFrameTime(ent_id: i32) -> f32;
        pub fn dota_cm_CDOTAGameRules_GetGameTime(ent_id: i32) -> f32;
        pub fn dota_cm_CDOTAGameRules_GetIetmStockDuration(ent_id: i32, arg1: i32, arg2_ptr: *const u8, arg2_len: usize, arg3: i32) -> f32;
        pub fn dota_cm_CDOTAGameRules_GetItemStockCount(ent_id: i32, arg1: i32, arg2_ptr: *const u8, arg2_len: usize, arg3: i32) -> i32;
        pub fn dota_cm_CDOTAGameRules_GetItemStockTime(ent_id: i32, arg1: i32, arg2_ptr: *const u8, arg2_len: usize, arg3: i32) -> f32;
        pub fn dota_cm_CDOTAGameRules_GetNeutralInitialSpawnOffset(ent_id: i32) -> f32;
        pub fn dota_cm_CDOTAGameRules_GetWeatherWindDirection(ent_id: i32, out_xyz: *mut f32);
        pub fn dota_cm_CDOTAGameRules_IsCheatMode(ent_id: i32) -> i32;
        pub fn dota_cm_CDOTAGameRules_IsDev(ent_id: i32) -> i32;
        pub fn dota_cm_CDOTAGameRules_IsHeroEnabledViaLists(ent_id: i32, arg1_ptr: *const u8, arg1_len: usize) -> i32;
        pub fn dota_cm_CDOTAGameRules_ShouldHideBlacklistedHeroes(ent_id: i32) -> i32;
        pub fn dota_cm_CDOTAGameRules_State_Get(ent_id: i32) -> i32;
        pub fn dota_cm_CDOTA_Buff_AddParticle(ent_id: i32, i: i32, bDestroyImmediately: i32, bStatusEffect: i32, iPriority: i32, bHeroEffect: i32, bOverheadEffect: i32);
        pub fn dota_cm_CDOTA_Buff_CheckStateToTable(ent_id: i32, table: i32);
        pub fn dota_cm_CDOTA_Buff_DecrementStackCount(ent_id: i32);
        pub fn dota_cm_CDOTA_Buff_Destroy(ent_id: i32);
        pub fn dota_cm_CDOTA_Buff_DestroyOnExpire(ent_id: i32) -> i32;
        pub fn dota_cm_CDOTA_Buff_ForceRefresh(ent_id: i32);
        pub fn dota_cm_CDOTA_Buff_GetAbility(ent_id: i32) -> i32;
        pub fn dota_cm_CDOTA_Buff_GetAuraDuration(ent_id: i32) -> f32;
        pub fn dota_cm_CDOTA_Buff_GetAuraOwner(ent_id: i32) -> i32;
        pub fn dota_cm_CDOTA_Buff_GetCaster(ent_id: i32) -> i32;
        pub fn dota_cm_CDOTA_Buff_GetCreationTime(ent_id: i32) -> f32;
        pub fn dota_cm_CDOTA_Buff_GetDieTime(ent_id: i32) -> f32;
        pub fn dota_cm_CDOTA_Buff_GetDuration(ent_id: i32) -> f32;
        pub fn dota_cm_CDOTA_Buff_GetElapsedTime(ent_id: i32) -> f32;
        pub fn dota_cm_CDOTA_Buff_GetLastAppliedTime(ent_id: i32) -> f32;
        pub fn dota_cm_CDOTA_Buff_GetParent(ent_id: i32) -> i32;
        pub fn dota_cm_CDOTA_Buff_GetRemainingTime(ent_id: i32) -> f32;
        pub fn dota_cm_CDOTA_Buff_GetSerialNumber(ent_id: i32) -> i32;
        pub fn dota_cm_CDOTA_Buff_GetStackCount(ent_id: i32) -> i32;
        pub fn dota_cm_CDOTA_Buff_HasFunction(ent_id: i32, iFunction: i32) -> i32;
        pub fn dota_cm_CDOTA_Buff_IncrementStackCount(ent_id: i32);
        pub fn dota_cm_CDOTA_Buff_IsDebuff(ent_id: i32) -> i32;
        pub fn dota_cm_CDOTA_Buff_IsHexDebuff(ent_id: i32) -> i32;
        pub fn dota_cm_CDOTA_Buff_IsStunDebuff(ent_id: i32) -> i32;
        pub fn dota_cm_CDOTA_Buff_SetDuration(ent_id: i32, flDuration: f32, bInformClient: i32);
        pub fn dota_cm_CDOTA_Buff_SetOverheadEffectOffset(ent_id: i32, flOffset: f32) -> i32;
        pub fn dota_cm_CDOTA_Buff_SetStackCount(ent_id: i32, iCount: i32);
        pub fn dota_cm_CDOTA_Buff_StartIntervalThink(ent_id: i32, flInterval: f32);
        pub fn dota_cm_CDOTA_Modifier_Lua_AllowIllusionDuplicate(ent_id: i32) -> i32;
        pub fn dota_cm_CDOTA_Modifier_Lua_CanParentBeAutoAttacked(ent_id: i32) -> i32;
        pub fn dota_cm_CDOTA_Modifier_Lua_DestroyOnExpire(ent_id: i32) -> i32;
        pub fn dota_cm_CDOTA_Modifier_Lua_GetAttributes(ent_id: i32) -> i32;
        pub fn dota_cm_CDOTA_Modifier_Lua_GetAuraDuration(ent_id: i32) -> f32;
        pub fn dota_cm_CDOTA_Modifier_Lua_GetAuraEntityReject(ent_id: i32, hEntity: i32) -> i32;
        pub fn dota_cm_CDOTA_Modifier_Lua_GetAuraRadius(ent_id: i32) -> f32;
        pub fn dota_cm_CDOTA_Modifier_Lua_GetAuraSearchFlags(ent_id: i32) -> i32;
        pub fn dota_cm_CDOTA_Modifier_Lua_GetAuraSearchTeam(ent_id: i32) -> i32;
        pub fn dota_cm_CDOTA_Modifier_Lua_GetAuraSearchType(ent_id: i32) -> i32;
        pub fn dota_cm_CDOTA_Modifier_Lua_GetCritDamage(ent_id: i32) -> f32;
        pub fn dota_cm_CDOTA_Modifier_Lua_GetEffectAttachType(ent_id: i32) -> i32;
        pub fn dota_cm_CDOTA_Modifier_Lua_GetPriority(ent_id: i32) -> i32;
        pub fn dota_cm_CDOTA_Modifier_Lua_HeroEffectPriority(ent_id: i32) -> i32;
        pub fn dota_cm_CDOTA_Modifier_Lua_IsAura(ent_id: i32) -> i32;
        pub fn dota_cm_CDOTA_Modifier_Lua_IsAuraActiveOnDeath(ent_id: i32) -> i32;
        pub fn dota_cm_CDOTA_Modifier_Lua_IsDebuff(ent_id: i32) -> i32;
        pub fn dota_cm_CDOTA_Modifier_Lua_IsHidden(ent_id: i32) -> i32;
        pub fn dota_cm_CDOTA_Modifier_Lua_IsPermanent(ent_id: i32) -> i32;
        pub fn dota_cm_CDOTA_Modifier_Lua_IsPurgable(ent_id: i32) -> i32;
        pub fn dota_cm_CDOTA_Modifier_Lua_IsPurgeException(ent_id: i32) -> i32;
        pub fn dota_cm_CDOTA_Modifier_Lua_IsStunDebuff(ent_id: i32) -> i32;
        pub fn dota_cm_CDOTA_Modifier_Lua_OnCreated(ent_id: i32, table: i32);
        pub fn dota_cm_CDOTA_Modifier_Lua_OnDestroy(ent_id: i32);
        pub fn dota_cm_CDOTA_Modifier_Lua_OnIntervalThink(ent_id: i32);
        pub fn dota_cm_CDOTA_Modifier_Lua_OnRefresh(ent_id: i32, table: i32);
        pub fn dota_cm_CDOTA_Modifier_Lua_OnRemoved(ent_id: i32, bDeath: i32);
        pub fn dota_cm_CDOTA_Modifier_Lua_OnStackCountChanged(ent_id: i32, iStackCount: i32);
        pub fn dota_cm_CDOTA_Modifier_Lua_PiercesDebuffImmunity(ent_id: i32) -> i32;
        pub fn dota_cm_CDOTA_Modifier_Lua_RemoveOnDeath(ent_id: i32) -> i32;
        pub fn dota_cm_CDOTA_Modifier_Lua_SetHasCustomTransmitterData(ent_id: i32, bHasCustomData: i32);
        pub fn dota_cm_CDOTA_Modifier_Lua_ShouldUseOverheadOffset(ent_id: i32) -> i32;
        pub fn dota_cm_CDOTA_Modifier_Lua_StatusEffectPriority(ent_id: i32) -> i32;
        pub fn dota_cm_CDebugOverlayScriptHelper_Box(ent_id: i32, arg1_x: f32, arg1_y: f32, arg1_z: f32, arg2_x: f32, arg2_y: f32, arg2_z: f32, arg3: i32, arg4: i32, arg5: i32, arg6: i32, arg7: i32, arg8: f32);
        pub fn dota_cm_CDebugOverlayScriptHelper_CircleScreenOriented(ent_id: i32, arg1_x: f32, arg1_y: f32, arg1_z: f32, arg2: f32, arg3: i32, arg4: i32, arg5: i32, arg6: i32, arg7: i32, arg8: f32);
        pub fn dota_cm_CDebugOverlayScriptHelper_Cone(ent_id: i32, arg1_x: f32, arg1_y: f32, arg1_z: f32, arg2_x: f32, arg2_y: f32, arg2_z: f32, arg3: f32, arg4: f32, arg5: i32, arg6: i32, arg7: i32, arg8: i32, arg9: i32, arg10: f32);
        pub fn dota_cm_CDebugOverlayScriptHelper_Cross(ent_id: i32, arg1_x: f32, arg1_y: f32, arg1_z: f32, arg2: f32, arg3: i32, arg4: i32, arg5: i32, arg6: i32, arg7: i32, arg8: f32);
        pub fn dota_cm_CDebugOverlayScriptHelper_Cross3D(ent_id: i32, arg1_x: f32, arg1_y: f32, arg1_z: f32, arg2: f32, arg3: i32, arg4: i32, arg5: i32, arg6: i32, arg7: i32, arg8: f32);
        pub fn dota_cm_CDebugOverlayScriptHelper_DrawTickMarkedLine(ent_id: i32, arg1_x: f32, arg1_y: f32, arg1_z: f32, arg2_x: f32, arg2_y: f32, arg2_z: f32, arg3: f32, arg4: i32, arg5: i32, arg6: i32, arg7: i32, arg8: i32, arg9: i32, arg10: f32);
        pub fn dota_cm_CDebugOverlayScriptHelper_EntityAttachments(ent_id: i32, arg1: i32, arg2: f32, arg3: f32);
        pub fn dota_cm_CDebugOverlayScriptHelper_EntityAxis(ent_id: i32, arg1: i32, arg2: f32, arg3: i32, arg4: f32);
        pub fn dota_cm_CDebugOverlayScriptHelper_EntityBounds(ent_id: i32, arg1: i32, arg2: i32, arg3: i32, arg4: i32, arg5: i32, arg6: i32, arg7: f32);
        pub fn dota_cm_CDebugOverlayScriptHelper_EntitySkeleton(ent_id: i32, arg1: i32, arg2: f32);
        pub fn dota_cm_CDebugOverlayScriptHelper_EntityText(ent_id: i32, arg1: i32, arg2: i32, arg3_ptr: *const u8, arg3_len: usize, arg4: i32, arg5: i32, arg6: i32, arg7: i32, arg8: f32);
        pub fn dota_cm_CDebugOverlayScriptHelper_HorzArrow(ent_id: i32, arg1_x: f32, arg1_y: f32, arg1_z: f32, arg2_x: f32, arg2_y: f32, arg2_z: f32, arg3: f32, arg4: i32, arg5: i32, arg6: i32, arg7: i32, arg8: i32, arg9: f32);
        pub fn dota_cm_CDebugOverlayScriptHelper_Line(ent_id: i32, arg1_x: f32, arg1_y: f32, arg1_z: f32, arg2_x: f32, arg2_y: f32, arg2_z: f32, arg3: i32, arg4: i32, arg5: i32, arg6: i32, arg7: i32, arg8: f32);
        pub fn dota_cm_CDebugOverlayScriptHelper_PopDebugOverlayScope(ent_id: i32);
        pub fn dota_cm_CDebugOverlayScriptHelper_SolidCone(ent_id: i32, arg1_x: f32, arg1_y: f32, arg1_z: f32, arg2_x: f32, arg2_y: f32, arg2_z: f32, arg3: f32, arg4: f32, arg5: i32, arg6: i32, arg7: i32, arg8: i32, arg9: i32, arg10: f32);
        pub fn dota_cm_CDebugOverlayScriptHelper_Sphere(ent_id: i32, arg1_x: f32, arg1_y: f32, arg1_z: f32, arg2: f32, arg3: i32, arg4: i32, arg5: i32, arg6: i32, arg7: i32, arg8: f32);
        pub fn dota_cm_CDebugOverlayScriptHelper_Text(ent_id: i32, arg1_x: f32, arg1_y: f32, arg1_z: f32, arg2: i32, arg3_ptr: *const u8, arg3_len: usize, arg4: f32, arg5: i32, arg6: i32, arg7: i32, arg8: i32, arg9: f32);
        pub fn dota_cm_CDebugOverlayScriptHelper_Triangle(ent_id: i32, arg1_x: f32, arg1_y: f32, arg1_z: f32, arg2_x: f32, arg2_y: f32, arg2_z: f32, arg3_x: f32, arg3_y: f32, arg3_z: f32, arg4: i32, arg5: i32, arg6: i32, arg7: i32, arg8: i32, arg9: f32);
        pub fn dota_cm_CDebugOverlayScriptHelper_VertArrow(ent_id: i32, arg1_x: f32, arg1_y: f32, arg1_z: f32, arg2_x: f32, arg2_y: f32, arg2_z: f32, arg3: f32, arg4: i32, arg5: i32, arg6: i32, arg7: i32, arg8: i32, arg9: f32);
        pub fn dota_cm_CDebugOverlayScriptHelper_YawArrow(ent_id: i32, arg1_x: f32, arg1_y: f32, arg1_z: f32, arg2: f32, arg3: f32, arg4: f32, arg5: i32, arg6: i32, arg7: i32, arg8: i32, arg9: i32, arg10: f32);
        pub fn dota_cm_CEntities_First(ent_id: i32) -> i32;
        pub fn dota_cm_CEntities_GetLocalPlayer(ent_id: i32) -> i32;
        pub fn dota_cm_CEntities_GetLocalPlayerController(ent_id: i32) -> i32;
        pub fn dota_cm_CEntities_GetLocalPlayerPawn(ent_id: i32) -> i32;
        pub fn dota_cm_CEntities_Next(ent_id: i32, arg1: i32) -> i32;
        pub fn dota_cm_CEntityInstance_ConnectOutput(ent_id: i32, arg1_ptr: *const u8, arg1_len: usize, arg2_ptr: *const u8, arg2_len: usize);
        pub fn dota_cm_CEntityInstance_Destroy(ent_id: i32);
        pub fn dota_cm_CEntityInstance_DisconnectOutput(ent_id: i32, arg1_ptr: *const u8, arg1_len: usize, arg2_ptr: *const u8, arg2_len: usize);
        pub fn dota_cm_CEntityInstance_DisconnectRedirectedOutput(ent_id: i32, arg1_ptr: *const u8, arg1_len: usize, arg2_ptr: *const u8, arg2_len: usize, arg3: i32);
        pub fn dota_cm_CEntityInstance_GetEntityHandle(ent_id: i32) -> i32;
        pub fn dota_cm_CEntityInstance_GetEntityIndex(ent_id: i32) -> i32;
        pub fn dota_cm_CEntityInstance_GetIntAttr(ent_id: i32, arg1_ptr: *const u8, arg1_len: usize) -> i32;
        pub fn dota_cm_CEntityInstance_GetOrCreatePrivateScriptScope(ent_id: i32) -> i32;
        pub fn dota_cm_CEntityInstance_GetOrCreatePublicScriptScope(ent_id: i32) -> i32;
        pub fn dota_cm_CEntityInstance_GetPrivateScriptScope(ent_id: i32) -> i32;
        pub fn dota_cm_CEntityInstance_GetPublicScriptScope(ent_id: i32) -> i32;
        pub fn dota_cm_CEntityInstance_RedirectOutput(ent_id: i32, arg1_ptr: *const u8, arg1_len: usize, arg2_ptr: *const u8, arg2_len: usize, arg3: i32);
        pub fn dota_cm_CEntityInstance_RemoveSelf(ent_id: i32);
        pub fn dota_cm_CEntityInstance_SetIntAttr(ent_id: i32, arg1_ptr: *const u8, arg1_len: usize, arg2: i32);
        pub fn dota_cm_CEntityInstance_entindex(ent_id: i32) -> i32;
        pub fn dota_cm_CInfoWorldLayer_HideWorldLayer(ent_id: i32);
        pub fn dota_cm_CInfoWorldLayer_ShowWorldLayer(ent_id: i32);
        pub fn dota_cm_CLogicRelay_Trigger(ent_id: i32, hActivator: i32, hCaller: i32);
        pub fn dota_cm_CNativeOutputs_AddOutput(ent_id: i32, arg1_ptr: *const u8, arg1_len: usize, arg2_ptr: *const u8, arg2_len: usize);
        pub fn dota_cm_CNativeOutputs_Init(ent_id: i32, arg1: i32);
        pub fn dota_cm_CPointTemplate_DeleteCreatedSpawnGroups(ent_id: i32);
        pub fn dota_cm_CPointTemplate_ForceSpawn(ent_id: i32);
        pub fn dota_cm_CPointTemplate_GetSpawnedEntities(ent_id: i32) -> i32;
        pub fn dota_cm_CPointTemplate_SetSpawnCallback(ent_id: i32, hCallbackFunc: i32, hCallbackScope: i32);
        pub fn dota_cm_CScriptParticleManager_CreateParticle(ent_id: i32, arg1_ptr: *const u8, arg1_len: usize, arg2: i32, arg3: i32) -> i32;
        pub fn dota_cm_CScriptParticleManager_CreateParticleForPlayer(ent_id: i32, arg1_ptr: *const u8, arg1_len: usize, arg2: i32, arg3: i32, arg4: i32) -> i32;
        pub fn dota_cm_CScriptParticleManager_CreateParticleForTeam(ent_id: i32, arg1_ptr: *const u8, arg1_len: usize, arg2: i32, arg3: i32, arg4: i32) -> i32;
        pub fn dota_cm_CScriptParticleManager_DestroyParticle(ent_id: i32, arg1: i32, arg2: i32);
        pub fn dota_cm_CScriptParticleManager_ReleaseParticleIndex(ent_id: i32, arg1: i32);
        pub fn dota_cm_CScriptParticleManager_SetParticleAlwaysSimulate(ent_id: i32, arg1: i32);
        pub fn dota_cm_CScriptParticleManager_SetParticleControl(ent_id: i32, arg1: i32, arg2: i32, arg3_x: f32, arg3_y: f32, arg3_z: f32);
        pub fn dota_cm_CScriptParticleManager_SetParticleControlForward(ent_id: i32, int_nFXIndex: i32, int_nPoint: i32, vForward_x: f32, vForward_y: f32, vForward_z: f32);
        pub fn dota_cm_CScriptParticleManager_SetParticleControlOrientation(ent_id: i32, arg1: i32, arg2: i32, arg3_x: f32, arg3_y: f32, arg3_z: f32, arg4_x: f32, arg4_y: f32, arg4_z: f32, arg5_x: f32, arg5_y: f32, arg5_z: f32);
        pub fn dota_cm_CScriptParticleManager_SetParticleControlOrientationFLU(ent_id: i32, arg1: i32, arg2: i32, arg3_x: f32, arg3_y: f32, arg3_z: f32, arg4_x: f32, arg4_y: f32, arg4_z: f32, arg5_x: f32, arg5_y: f32, arg5_z: f32);
        pub fn dota_cm_CScriptParticleManager_SetParticleControlTransform(ent_id: i32, int_nFXIndex: i32, int_nPoint: i32, vOrigin_x: f32, vOrigin_y: f32, vOrigin_z: f32, qAngles_x: f32, qAngles_y: f32, qAngles_z: f32);
        pub fn dota_cm_CScriptParticleManager_SetParticleControlTransformForward(ent_id: i32, int_nFXIndex: i32, int_nPoint: i32, vOrigin_x: f32, vOrigin_y: f32, vOrigin_z: f32, vForward_x: f32, vForward_y: f32, vForward_z: f32);
        pub fn dota_cm_CScriptParticleManager_SetParticleFoWProperties(ent_id: i32, arg1: i32, arg2: i32, arg3: i32, arg4: f32);
        pub fn dota_cm_CScriptParticleManager_SetParticleShouldCheckFoW(ent_id: i32, arg1: i32, arg2: i32) -> i32;
        pub fn dota_cm_CScriptPrecacheContext_AddResource(ent_id: i32, arg1_ptr: *const u8, arg1_len: usize);
        pub fn dota_cm_C_BaseEntity_GetHealth(ent_id: i32) -> i32;
        pub fn dota_cm_C_BaseEntity_GetMaxHealth(ent_id: i32) -> i32;
        pub fn dota_cm_C_BaseEntity_GetTeamNumber(ent_id: i32) -> i32;
        pub fn dota_cm_C_BaseEntity_SetContextThink(ent_id: i32, pszContextName_ptr: *const u8, pszContextName_len: usize, hThinkFunc: i32, flInterval: f32);
        pub fn dota_cm_C_BaseModelEntity_GetRenderAlpha(ent_id: i32) -> i32;
        pub fn dota_cm_C_DOTABaseAbility_GetBehavior(ent_id: i32) -> f32;
        pub fn dota_cm_C_DOTABaseAbility_GetBehaviorInt(ent_id: i32) -> i32;
        pub fn dota_cm_C_DOTABaseAbility_GetCastPointModifier(ent_id: i32) -> f32;
        pub fn dota_cm_C_DOTABaseAbility_GetCaster(ent_id: i32) -> i32;
        pub fn dota_cm_C_DOTABaseAbility_GetCurrentAbilityCharges(ent_id: i32) -> i32;
        pub fn dota_cm_C_DOTABaseAbility_GetLevel(ent_id: i32) -> i32;
        pub fn dota_cm_C_DOTABaseAbility_GetToggleState(ent_id: i32) -> i32;
        pub fn dota_cm_C_DOTABaseAbility_IsItem(ent_id: i32) -> i32;
        pub fn dota_cm_C_DOTAPlayerController_GetActiveAbility(ent_id: i32) -> i32;
        pub fn dota_cm_C_DOTAPlayerController_GetQueryUnit(ent_id: i32) -> i32;
        pub fn dota_cm_C_DOTAPlayerController_ShouldDisplayInWorldUIElements(ent_id: i32) -> i32;
        pub fn dota_cm_C_DOTA_Ability_Lua_CastFilterResult(ent_id: i32) -> i32;
        pub fn dota_cm_C_DOTA_Ability_Lua_CastFilterResultLocation(ent_id: i32, vLocation_x: f32, vLocation_y: f32, vLocation_z: f32) -> i32;
        pub fn dota_cm_C_DOTA_Ability_Lua_CastFilterResultTarget(ent_id: i32, hTarget: i32) -> i32;
        pub fn dota_cm_C_DOTA_Ability_Lua_GetAOERadius(ent_id: i32) -> f32;
        pub fn dota_cm_C_DOTA_Ability_Lua_GetAbilityChargeRestoreTime(ent_id: i32, iLevel: i32) -> f32;
        pub fn dota_cm_C_DOTA_Ability_Lua_GetCastPoint(ent_id: i32) -> f32;
        pub fn dota_cm_C_DOTA_Ability_Lua_GetCastRange(ent_id: i32, vLocation_x: f32, vLocation_y: f32, vLocation_z: f32, hTarget: i32) -> i32;
        pub fn dota_cm_C_DOTA_Ability_Lua_GetCastRangeBonus(ent_id: i32, hTarget: i32, iPseudoCastRange: i32) -> i32;
        pub fn dota_cm_C_DOTA_Ability_Lua_GetChannelStartTime(ent_id: i32) -> f32;
        pub fn dota_cm_C_DOTA_Ability_Lua_GetChannelTime(ent_id: i32) -> f32;
        pub fn dota_cm_C_DOTA_Ability_Lua_GetChannelledHealthCostPerSecond(ent_id: i32, iLevel: i32) -> i32;
        pub fn dota_cm_C_DOTA_Ability_Lua_GetChannelledManaCostPerSecond(ent_id: i32, iLevel: i32) -> i32;
        pub fn dota_cm_C_DOTA_Ability_Lua_GetCooldown(ent_id: i32, iLevel: i32) -> f32;
        pub fn dota_cm_C_DOTA_Ability_Lua_GetEffectiveCastRange(ent_id: i32, vLocation_x: f32, vLocation_y: f32, vLocation_z: f32, hTarget: i32) -> i32;
        pub fn dota_cm_C_DOTA_Ability_Lua_GetGoldCost(ent_id: i32, iLevel: i32) -> i32;
        pub fn dota_cm_C_DOTA_Ability_Lua_GetHealthCost(ent_id: i32, iLevel: i32) -> i32;
        pub fn dota_cm_C_DOTA_Ability_Lua_GetManaCost(ent_id: i32, iLevel: i32) -> i32;
        pub fn dota_cm_C_DOTA_Ability_Lua_IsAttributeBonus(ent_id: i32) -> i32;
        pub fn dota_cm_C_DOTA_Ability_Lua_IsHiddenAbilityCastable(ent_id: i32) -> i32;
        pub fn dota_cm_C_DOTA_Ability_Lua_PiercesDebuffImmunity(ent_id: i32) -> i32;
        pub fn dota_cm_C_DOTA_BaseNPC_FindAbilityByName(ent_id: i32, pAbilityName_ptr: *const u8, pAbilityName_len: usize) -> i32;
        pub fn dota_cm_C_DOTA_BaseNPC_GetAbilityCount(ent_id: i32) -> i32;
        pub fn dota_cm_C_DOTA_BaseNPC_GetAttackSpeed(ent_id: i32, bIgnoreTempAttackSpeed: i32) -> f32;
        pub fn dota_cm_C_DOTA_BaseNPC_GetAttacksPerSecond(ent_id: i32, bIgnoreTempAttackSpeed: i32) -> f32;
        pub fn dota_cm_C_DOTA_BaseNPC_GetBaseAttackTime(ent_id: i32, bIgnoreModifiers: i32) -> f32;
        pub fn dota_cm_C_DOTA_BaseNPC_GetBaseMagicalResistanceValue(ent_id: i32) -> f32;
        pub fn dota_cm_C_DOTA_BaseNPC_GetBaseMoveSpeed(ent_id: i32) -> f32;
        pub fn dota_cm_C_DOTA_BaseNPC_GetCastRangeBonus(ent_id: i32) -> f32;
        pub fn dota_cm_C_DOTA_BaseNPC_GetCollisionPadding(ent_id: i32) -> f32;
        pub fn dota_cm_C_DOTA_BaseNPC_GetCooldownReduction(ent_id: i32) -> f32;
        pub fn dota_cm_C_DOTA_BaseNPC_GetCurrentVisionRange(ent_id: i32) -> i32;
        pub fn dota_cm_C_DOTA_BaseNPC_GetDamageMax(ent_id: i32) -> i32;
        pub fn dota_cm_C_DOTA_BaseNPC_GetDamageMin(ent_id: i32) -> i32;
        pub fn dota_cm_C_DOTA_BaseNPC_GetDayTimeVisionRange(ent_id: i32) -> i32;
        pub fn dota_cm_C_DOTA_BaseNPC_GetHasteFactor(ent_id: i32) -> f32;
        pub fn dota_cm_C_DOTA_BaseNPC_GetHealthPercent(ent_id: i32) -> i32;
        pub fn dota_cm_C_DOTA_BaseNPC_GetHullRadius(ent_id: i32) -> f32;
        pub fn dota_cm_C_DOTA_BaseNPC_GetIdealSpeed(ent_id: i32) -> f32;
        pub fn dota_cm_C_DOTA_BaseNPC_GetIdealSpeedNoSlows(ent_id: i32) -> f32;
        pub fn dota_cm_C_DOTA_BaseNPC_GetIncreasedAttackSpeed(ent_id: i32, bIgnoreTempAttackSpeed: i32) -> f32;
        pub fn dota_cm_C_DOTA_BaseNPC_GetLevel(ent_id: i32) -> i32;
        pub fn dota_cm_C_DOTA_BaseNPC_GetMana(ent_id: i32) -> f32;
        pub fn dota_cm_C_DOTA_BaseNPC_GetManaRegen(ent_id: i32) -> f32;
        pub fn dota_cm_C_DOTA_BaseNPC_GetMaxMana(ent_id: i32) -> f32;
        pub fn dota_cm_C_DOTA_BaseNPC_GetModelRadius(ent_id: i32) -> f32;
        pub fn dota_cm_C_DOTA_BaseNPC_GetModifierStackCount(ent_id: i32, pszScriptName_ptr: *const u8, pszScriptName_len: usize, hCaster: i32) -> i32;
        pub fn dota_cm_C_DOTA_BaseNPC_GetMoveSpeedModifier(ent_id: i32, flBaseSpeed: f32, bReturnUnslowed: i32) -> f32;
        pub fn dota_cm_C_DOTA_BaseNPC_GetNightTimeVisionRange(ent_id: i32) -> i32;
        pub fn dota_cm_C_DOTA_BaseNPC_GetOpposingTeamNumber(ent_id: i32) -> i32;
        pub fn dota_cm_C_DOTA_BaseNPC_GetPaddedCollisionRadius(ent_id: i32) -> f32;
        pub fn dota_cm_C_DOTA_BaseNPC_GetPhysicalArmorBaseValue(ent_id: i32) -> f32;
        pub fn dota_cm_C_DOTA_BaseNPC_GetPhysicalArmorValue(ent_id: i32, bIgnoreBase: i32) -> f32;
        pub fn dota_cm_C_DOTA_BaseNPC_GetPlayerOwnerID(ent_id: i32) -> i32;
        pub fn dota_cm_C_DOTA_BaseNPC_GetSecondsPerAttack(ent_id: i32, bIgnoreTempAttackSpeed: i32) -> f32;
        pub fn dota_cm_C_DOTA_BaseNPC_GetTotalPurchasedUpgradeGoldCost(ent_id: i32) -> i32;
        pub fn dota_cm_C_DOTA_BaseNPC_HasAttackCapability(ent_id: i32) -> i32;
        pub fn dota_cm_C_DOTA_BaseNPC_HasFlyMovementCapability(ent_id: i32) -> i32;
        pub fn dota_cm_C_DOTA_BaseNPC_HasFlyingVision(ent_id: i32) -> i32;
        pub fn dota_cm_C_DOTA_BaseNPC_HasGroundMovementCapability(ent_id: i32) -> i32;
        pub fn dota_cm_C_DOTA_BaseNPC_HasItemInInventory(ent_id: i32, pItemName_ptr: *const u8, pItemName_len: usize) -> i32;
        pub fn dota_cm_C_DOTA_BaseNPC_HasModifier(ent_id: i32, pszScriptName_ptr: *const u8, pszScriptName_len: usize) -> i32;
        pub fn dota_cm_C_DOTA_BaseNPC_HasMovementCapability(ent_id: i32) -> i32;
        pub fn dota_cm_C_DOTA_BaseNPC_HasScepter(ent_id: i32) -> i32;
        pub fn dota_cm_C_DOTA_BaseNPC_IsAncient(ent_id: i32) -> i32;
        pub fn dota_cm_C_DOTA_BaseNPC_IsAttackImmune(ent_id: i32) -> i32;
        pub fn dota_cm_C_DOTA_BaseNPC_IsBarracks(ent_id: i32) -> i32;
        pub fn dota_cm_C_DOTA_BaseNPC_IsBlind(ent_id: i32) -> i32;
        pub fn dota_cm_C_DOTA_BaseNPC_IsBoss(ent_id: i32) -> i32;
        pub fn dota_cm_C_DOTA_BaseNPC_IsBuilding(ent_id: i32) -> i32;
        pub fn dota_cm_C_DOTA_BaseNPC_IsCommandRestricted(ent_id: i32) -> i32;
        pub fn dota_cm_C_DOTA_BaseNPC_IsConsideredHero(ent_id: i32) -> i32;
        pub fn dota_cm_C_DOTA_BaseNPC_IsControllableByAnyPlayer(ent_id: i32) -> i32;
        pub fn dota_cm_C_DOTA_BaseNPC_IsCourier(ent_id: i32) -> i32;
        pub fn dota_cm_C_DOTA_BaseNPC_IsCreature(ent_id: i32) -> i32;
        pub fn dota_cm_C_DOTA_BaseNPC_IsCreep(ent_id: i32) -> i32;
        pub fn dota_cm_C_DOTA_BaseNPC_IsCreepHero(ent_id: i32) -> i32;
        pub fn dota_cm_C_DOTA_BaseNPC_IsDebuffImmune(ent_id: i32) -> i32;
        pub fn dota_cm_C_DOTA_BaseNPC_IsDisarmed(ent_id: i32) -> i32;
        pub fn dota_cm_C_DOTA_BaseNPC_IsDominated(ent_id: i32) -> i32;
        pub fn dota_cm_C_DOTA_BaseNPC_IsEvadeDisabled(ent_id: i32) -> i32;
        pub fn dota_cm_C_DOTA_BaseNPC_IsFeared(ent_id: i32) -> i32;
        pub fn dota_cm_C_DOTA_BaseNPC_IsFort(ent_id: i32) -> i32;
        pub fn dota_cm_C_DOTA_BaseNPC_IsFrozen(ent_id: i32) -> i32;
        pub fn dota_cm_C_DOTA_BaseNPC_IsHero(ent_id: i32) -> i32;
        pub fn dota_cm_C_DOTA_BaseNPC_IsHexed(ent_id: i32) -> i32;
        pub fn dota_cm_C_DOTA_BaseNPC_IsIllusion(ent_id: i32) -> i32;
        pub fn dota_cm_C_DOTA_BaseNPC_IsInventoryEnabled(ent_id: i32) -> i32;
        pub fn dota_cm_C_DOTA_BaseNPC_IsInvisible(ent_id: i32) -> i32;
        pub fn dota_cm_C_DOTA_BaseNPC_IsInvulnerable(ent_id: i32) -> i32;
        pub fn dota_cm_C_DOTA_BaseNPC_IsLowAttackPriority(ent_id: i32) -> i32;
        pub fn dota_cm_C_DOTA_BaseNPC_IsMagicImmune(ent_id: i32) -> i32;
        pub fn dota_cm_C_DOTA_BaseNPC_IsMoving(ent_id: i32) -> i32;
        pub fn dota_cm_C_DOTA_BaseNPC_IsMuted(ent_id: i32) -> i32;
        pub fn dota_cm_C_DOTA_BaseNPC_IsNeutralUnitType(ent_id: i32) -> i32;
        pub fn dota_cm_C_DOTA_BaseNPC_IsNightmared(ent_id: i32) -> i32;
        pub fn dota_cm_C_DOTA_BaseNPC_IsOther(ent_id: i32) -> i32;
        pub fn dota_cm_C_DOTA_BaseNPC_IsOutOfGame(ent_id: i32) -> i32;
        pub fn dota_cm_C_DOTA_BaseNPC_IsOwnedByAnyPlayer(ent_id: i32) -> i32;
        pub fn dota_cm_C_DOTA_BaseNPC_IsPhantom(ent_id: i32) -> i32;
        pub fn dota_cm_C_DOTA_BaseNPC_IsRangedAttacker(ent_id: i32) -> i32;
        pub fn dota_cm_C_DOTA_BaseNPC_IsRealHero(ent_id: i32) -> i32;
        pub fn dota_cm_C_DOTA_BaseNPC_IsRooted(ent_id: i32) -> i32;
        pub fn dota_cm_C_DOTA_BaseNPC_IsSilenced(ent_id: i32) -> i32;
        pub fn dota_cm_C_DOTA_BaseNPC_IsSpeciallyDeniable(ent_id: i32) -> i32;
        pub fn dota_cm_C_DOTA_BaseNPC_IsSpeciallyUndeniable(ent_id: i32) -> i32;
        pub fn dota_cm_C_DOTA_BaseNPC_IsStrongIllusion(ent_id: i32) -> i32;
        pub fn dota_cm_C_DOTA_BaseNPC_IsStunned(ent_id: i32) -> i32;
        pub fn dota_cm_C_DOTA_BaseNPC_IsSummoned(ent_id: i32) -> i32;
        pub fn dota_cm_C_DOTA_BaseNPC_IsTaunted(ent_id: i32) -> i32;
        pub fn dota_cm_C_DOTA_BaseNPC_IsTower(ent_id: i32) -> i32;
        pub fn dota_cm_C_DOTA_BaseNPC_IsUnselectable(ent_id: i32) -> i32;
        pub fn dota_cm_C_DOTA_BaseNPC_IsUntargetable(ent_id: i32) -> i32;
        pub fn dota_cm_C_DOTA_BaseNPC_IsUntargetableFrom(ent_id: i32, pTargettingSource: i32) -> i32;
        pub fn dota_cm_C_DOTA_BaseNPC_NoHealthBar(ent_id: i32) -> i32;
        pub fn dota_cm_C_DOTA_BaseNPC_NoTeamMoveTo(ent_id: i32) -> i32;
        pub fn dota_cm_C_DOTA_BaseNPC_NoTeamSelect(ent_id: i32) -> i32;
        pub fn dota_cm_C_DOTA_BaseNPC_NoUnitCollision(ent_id: i32) -> i32;
        pub fn dota_cm_C_DOTA_BaseNPC_NotOnMinimap(ent_id: i32) -> i32;
        pub fn dota_cm_C_DOTA_BaseNPC_NotOnMinimapForEnemies(ent_id: i32) -> i32;
        pub fn dota_cm_C_DOTA_BaseNPC_PassivesDisabled(ent_id: i32) -> i32;
        pub fn dota_cm_C_DOTA_BaseNPC_ProvidesVision(ent_id: i32) -> i32;
        pub fn dota_cm_C_DOTA_BaseNPC_Script_GetAttackRange(ent_id: i32) -> f32;
        pub fn dota_cm_C_DOTA_BaseNPC_Script_GetMagicalArmorValue(ent_id: i32, inflictor: i32) -> f32;
        pub fn dota_cm_C_DOTA_BaseNPC_Script_IsDeniable(ent_id: i32) -> i32;
        pub fn dota_cm_C_DOTA_BaseNPC_UnitCanRespawn(ent_id: i32) -> i32;
        pub fn dota_cm_C_DOTA_BaseNPC_Hero_GetAgility(ent_id: i32) -> f32;
        pub fn dota_cm_C_DOTA_BaseNPC_Hero_GetHeroFacetID(ent_id: i32) -> i32;
        pub fn dota_cm_C_DOTA_BaseNPC_Hero_GetIntellect(ent_id: i32, bSkipNoConsume: i32) -> f32;
        pub fn dota_cm_C_DOTA_BaseNPC_Hero_GetStrength(ent_id: i32) -> f32;
        pub fn dota_cm_C_DOTA_Item_CanOnlyPlayerHeroPickup(ent_id: i32) -> i32;
        pub fn dota_cm_C_DOTA_Item_GetCurrentCharges(ent_id: i32) -> i32;
        pub fn dota_cm_C_DOTA_Item_GetInitialCharges(ent_id: i32) -> i32;
        pub fn dota_cm_C_DOTA_Item_GetItemSlot(ent_id: i32) -> i32;
        pub fn dota_cm_C_DOTA_Item_GetSecondaryCharges(ent_id: i32) -> i32;
        pub fn dota_cm_C_DOTA_Item_GetShareability(ent_id: i32) -> i32;
        pub fn dota_cm_C_DOTA_Item_IsAlertableItem(ent_id: i32) -> i32;
        pub fn dota_cm_C_DOTA_Item_IsCastOnPickup(ent_id: i32) -> i32;
        pub fn dota_cm_C_DOTA_Item_IsDisassemblable(ent_id: i32) -> i32;
        pub fn dota_cm_C_DOTA_Item_IsDroppable(ent_id: i32) -> i32;
        pub fn dota_cm_C_DOTA_Item_IsInBackpack(ent_id: i32) -> i32;
        pub fn dota_cm_C_DOTA_Item_IsItem(ent_id: i32) -> i32;
        pub fn dota_cm_C_DOTA_Item_IsKillable(ent_id: i32) -> i32;
        pub fn dota_cm_C_DOTA_Item_IsMuted(ent_id: i32) -> i32;
        pub fn dota_cm_C_DOTA_Item_IsPermanent(ent_id: i32) -> i32;
        pub fn dota_cm_C_DOTA_Item_IsPurchasable(ent_id: i32) -> i32;
        pub fn dota_cm_C_DOTA_Item_IsRecipe(ent_id: i32) -> i32;
        pub fn dota_cm_C_DOTA_Item_IsRecipeGenerated(ent_id: i32) -> i32;
        pub fn dota_cm_C_DOTA_Item_IsSellable(ent_id: i32) -> i32;
        pub fn dota_cm_C_DOTA_Item_IsStackable(ent_id: i32) -> i32;
        pub fn dota_cm_C_DOTA_Item_RequiresCharges(ent_id: i32) -> i32;
        pub fn dota_cm_C_DOTA_Item_Lua_CastFilterResult(ent_id: i32) -> i32;
        pub fn dota_cm_C_DOTA_Item_Lua_CastFilterResultLocation(ent_id: i32, vLocation_x: f32, vLocation_y: f32, vLocation_z: f32) -> i32;
        pub fn dota_cm_C_DOTA_Item_Lua_CastFilterResultTarget(ent_id: i32, hTarget: i32) -> i32;
        pub fn dota_cm_C_DOTA_Item_Lua_GetAOERadius(ent_id: i32) -> f32;
        pub fn dota_cm_C_DOTA_Item_Lua_GetBehavior(ent_id: i32) -> f32;
        pub fn dota_cm_C_DOTA_Item_Lua_GetCastRange(ent_id: i32, vLocation_x: f32, vLocation_y: f32, vLocation_z: f32, hTarget: i32) -> i32;
        pub fn dota_cm_C_DOTA_Item_Lua_GetChannelStartTime(ent_id: i32) -> f32;
        pub fn dota_cm_C_DOTA_Item_Lua_GetChannelTime(ent_id: i32) -> f32;
        pub fn dota_cm_C_DOTA_Item_Lua_GetChannelledHealthCostPerSecond(ent_id: i32, iLevel: i32) -> i32;
        pub fn dota_cm_C_DOTA_Item_Lua_GetChannelledManaCostPerSecond(ent_id: i32, iLevel: i32) -> i32;
        pub fn dota_cm_C_DOTA_Item_Lua_GetCooldown(ent_id: i32, iLevel: i32) -> f32;
        pub fn dota_cm_C_DOTA_Item_Lua_GetEffectiveCastRange(ent_id: i32, vLocation_x: f32, vLocation_y: f32, vLocation_z: f32, hTarget: i32) -> i32;
        pub fn dota_cm_C_DOTA_Item_Lua_GetGoldCost(ent_id: i32, iLevel: i32) -> i32;
        pub fn dota_cm_C_DOTA_Item_Lua_GetHealthCost(ent_id: i32, iLevel: i32) -> i32;
        pub fn dota_cm_C_DOTA_Item_Lua_GetManaCost(ent_id: i32, iLevel: i32) -> i32;
        pub fn dota_cm_C_DOTA_Item_Lua_IsMuted(ent_id: i32) -> i32;
        pub fn dota_cm_C_PointWorldText_SetMessage(ent_id: i32, pMessage_ptr: *const u8, pMessage_len: usize);
        pub fn dota_cm_Convars_GetCommandClient(ent_id: i32) -> i32;
        pub fn dota_cm_Convars_GetDOTACommandClient(ent_id: i32) -> i32;
        pub fn dota_cm_Convars_RegisterCommand(ent_id: i32, arg1_ptr: *const u8, arg1_len: usize, arg2: i32, arg3_ptr: *const u8, arg3_len: usize, arg4: i32);
        pub fn dota_cm_Convars_RegisterConvar(ent_id: i32, arg1_ptr: *const u8, arg1_len: usize, arg2_ptr: *const u8, arg2_len: usize, arg3_ptr: *const u8, arg3_len: usize, arg4: i32);
        pub fn dota_cm_Convars_SetBool(ent_id: i32, arg1_ptr: *const u8, arg1_len: usize, arg2: i32);
        pub fn dota_cm_Convars_SetFloat(ent_id: i32, arg1_ptr: *const u8, arg1_len: usize, arg2: f32);
        pub fn dota_cm_Convars_SetInt(ent_id: i32, arg1_ptr: *const u8, arg1_len: usize, arg2: i32);
        pub fn dota_cm_Convars_SetStr(ent_id: i32, arg1_ptr: *const u8, arg1_len: usize, arg2_ptr: *const u8, arg2_len: usize);
        pub fn dota_cg_AngleDiff(arg1: f32, arg2: f32) -> f32;
        pub fn dota_cg_AnglesToVector(arg1_x: f32, arg1_y: f32, arg1_z: f32, out_xyz: *mut f32);
        pub fn dota_cg_AppendToLogFile(arg1_ptr: *const u8, arg1_len: usize, arg2_ptr: *const u8, arg2_len: usize);
        pub fn dota_cg_CalcClosestPointOnEntityOBB(arg1: i32, arg2_x: f32, arg2_y: f32, arg2_z: f32, out_xyz: *mut f32);
        pub fn dota_cg_CalcDistanceBetweenEntityOBB(arg1: i32, arg2: i32) -> f32;
        pub fn dota_cg_CalcDistanceToLineSegment2D(arg1_x: f32, arg1_y: f32, arg1_z: f32, arg2_x: f32, arg2_y: f32, arg2_z: f32, arg3_x: f32, arg3_y: f32, arg3_z: f32) -> f32;
        pub fn dota_cg_CancelEntityIOEvents(arg1: i32);
        pub fn dota_cg_CreateEffect(arg1: i32) -> i32;
        pub fn dota_cg_CreateHTTPRequest(arg1_ptr: *const u8, arg1_len: usize, arg2_ptr: *const u8, arg2_len: usize) -> i32;
        pub fn dota_cg_CreateHTTPRequestScriptVM(arg1_ptr: *const u8, arg1_len: usize, arg2_ptr: *const u8, arg2_len: usize) -> i32;
        pub fn dota_cg_CreateUniformRandomStream(arg1: i32) -> i32;
        pub fn dota_cg_CrossVectors(arg1_x: f32, arg1_y: f32, arg1_z: f32, arg2_x: f32, arg2_y: f32, arg2_z: f32, out_xyz: *mut f32);
        pub fn dota_cg_DebugBreak();
        pub fn dota_cg_DebugDrawClear();
        pub fn dota_cg_DebugDrawScreenTextLine(x: f32, y: f32, lineOffset: i32, text_ptr: *const u8, text_len: usize, r: i32, g: i32, b: i32, a: i32, duration: f32);
        pub fn dota_cg_DebugScreenTextPretty(x: f32, y: f32, lineOffset: i32, text_ptr: *const u8, text_len: usize, r: i32, g: i32, b: i32, a: i32, duration: f32, font_ptr: *const u8, font_len: usize, size: i32, bBold: i32);
        pub fn dota_cg_DoIncludeScript(arg1_ptr: *const u8, arg1_len: usize, arg2: i32) -> i32;
        pub fn dota_cg_DoScriptAssert(arg1: i32, arg2_ptr: *const u8, arg2_len: usize);
        pub fn dota_cg_EmitSoundOn(arg1_ptr: *const u8, arg1_len: usize, arg2: i32);
        pub fn dota_cg_EmitSoundOnClient(arg1_ptr: *const u8, arg1_len: usize, arg2: i32);
        pub fn dota_cg_EntIndexToHScript(arg1: i32) -> i32;
        pub fn dota_cg_ExponentialDecay(arg1: f32, arg2: f32, arg3: f32) -> f32;
        pub fn dota_cg_FireEntityIOInputNameOnly(arg1: i32, arg2_ptr: *const u8, arg2_len: usize);
        pub fn dota_cg_FireEntityIOInputString(arg1: i32, arg2_ptr: *const u8, arg2_len: usize, arg3_ptr: *const u8, arg3_len: usize);
        pub fn dota_cg_FireEntityIOInputVec(arg1: i32, arg2_ptr: *const u8, arg2_len: usize, arg3_x: f32, arg3_y: f32, arg3_z: f32);
        pub fn dota_cg_FireGameEvent(arg1_ptr: *const u8, arg1_len: usize, arg2: i32);
        pub fn dota_cg_FireGameEventLocal(arg1_ptr: *const u8, arg1_len: usize, arg2: i32);
        pub fn dota_cg_FrameTime() -> f32;
        pub fn dota_cg_GetActiveSpawnGroupHandle() -> i32;
        pub fn dota_cg_GetFrameCount() -> i32;
        pub fn dota_cg_GetListenServerHost() -> i32;
        pub fn dota_cg_GetLocalPlayerID() -> i32;
        pub fn dota_cg_GetLocalPlayerTeam(arg1: i32) -> i32;
        pub fn dota_cg_GetMaxOutputDelay(arg1: i32, arg2_ptr: *const u8, arg2_len: usize) -> f32;
        pub fn dota_cg_GetPhysAngularVelocity(arg1: i32, out_xyz: *mut f32);
        pub fn dota_cg_GetPhysVelocity(arg1: i32, out_xyz: *mut f32);
        pub fn dota_cg_InitLogFile(arg1_ptr: *const u8, arg1_len: usize, arg2_ptr: *const u8, arg2_len: usize);
        pub fn dota_cg_IsClient() -> i32;
        pub fn dota_cg_IsDedicatedServer() -> i32;
        pub fn dota_cg_IsDotaAltPressed() -> i32;
        pub fn dota_cg_IsDotaCtrlPressed() -> i32;
        pub fn dota_cg_IsInToolsMode() -> i32;
        pub fn dota_cg_IsMarkedForDeletion(arg1: i32) -> i32;
        pub fn dota_cg_IsServer() -> i32;
        pub fn dota_cg_IsValidEntity(arg1: i32) -> i32;
        pub fn dota_cg_LerpVectors(arg1_x: f32, arg1_y: f32, arg1_z: f32, arg2_x: f32, arg2_y: f32, arg2_z: f32, arg3: f32, out_xyz: *mut f32);
        pub fn dota_cg_LinkLuaModifier(arg1_ptr: *const u8, arg1_len: usize, arg2_ptr: *const u8, arg2_len: usize, arg3: i32);
        pub fn dota_cg_ListenToGameEvent(arg1_ptr: *const u8, arg1_len: usize, arg2: i32, arg3: i32) -> i32;
        pub fn dota_cg_MakeStringToken(arg1_ptr: *const u8, arg1_len: usize) -> i32;
        pub fn dota_cg_ManuallyTriggerSpawnGroupCompletion(arg1: i32);
        pub fn dota_cg_Msg(arg1_ptr: *const u8, arg1_len: usize);
        pub fn dota_cg_Plat_FloatTime() -> f32;
        pub fn dota_cg_PlayerInstanceFromIndex(arg1: i32) -> i32;
        pub fn dota_cg_PrecacheEntityFromTable(arg1_ptr: *const u8, arg1_len: usize, arg2: i32, arg3: i32);
        pub fn dota_cg_PrecacheEntityListFromTable(arg1: i32, arg2: i32);
        pub fn dota_cg_PrintLinkedConsoleMessage(arg1_ptr: *const u8, arg1_len: usize, arg2_ptr: *const u8, arg2_len: usize);
        pub fn dota_cg_QSlerp(arg1_x: f32, arg1_y: f32, arg1_z: f32, arg2_x: f32, arg2_y: f32, arg2_z: f32, arg3: f32, out_xyz: *mut f32);
        pub fn dota_cg_RandomFloatWrapper(arg1: f32, arg2: f32) -> f32;
        pub fn dota_cg_RandomInt(arg1: i32, arg2: i32) -> i32;
        pub fn dota_cg_RegisterSpawnGroupFilterProxy(arg1_ptr: *const u8, arg1_len: usize);
        pub fn dota_cg_ReloadMOTD();
        pub fn dota_cg_RemoveSpawnGroupFilterProxy(arg1_ptr: *const u8, arg1_len: usize);
        pub fn dota_cg_RotateOrientation(arg1_x: f32, arg1_y: f32, arg1_z: f32, arg2_x: f32, arg2_y: f32, arg2_z: f32, out_xyz: *mut f32);
        pub fn dota_cg_RotationDelta(arg1_x: f32, arg1_y: f32, arg1_z: f32, arg2_x: f32, arg2_y: f32, arg2_z: f32, out_xyz: *mut f32);
        pub fn dota_cg_RotationDeltaAsAngularVelocity(arg1_x: f32, arg1_y: f32, arg1_z: f32, arg2_x: f32, arg2_y: f32, arg2_z: f32, out_xyz: *mut f32);
        pub fn dota_cg_Script_RandomFloat(arg1: f32, arg2: f32) -> f32;
        pub fn dota_cg_SendToConsole(arg1_ptr: *const u8, arg1_len: usize);
        pub fn dota_cg_SetOpvarFloatAll(arg1_ptr: *const u8, arg1_len: usize, arg2_ptr: *const u8, arg2_len: usize, arg3_ptr: *const u8, arg3_len: usize, arg4: f32);
        pub fn dota_cg_SetOpvarFloatPlayer(arg1_ptr: *const u8, arg1_len: usize, arg2_ptr: *const u8, arg2_len: usize, arg3_ptr: *const u8, arg3_len: usize, arg4: f32, arg5: i32);
        pub fn dota_cg_SetPhysAngularVelocity(arg1: i32, arg2_x: f32, arg2_y: f32, arg2_z: f32);
        pub fn dota_cg_SetQuestName(arg1_ptr: *const u8, arg1_len: usize);
        pub fn dota_cg_SetQuestPhase(arg1: i32);
        pub fn dota_cg_SetRenderingEnabled(arg1: i32, arg2: i32);
        pub fn dota_cg_SpawnEntityFromTableAsynchronous(arg1_ptr: *const u8, arg1_len: usize, arg2: i32, arg3: i32, arg4: i32);
        pub fn dota_cg_SpawnEntityFromTableSynchronous(arg1_ptr: *const u8, arg1_len: usize, arg2: i32) -> i32;
        pub fn dota_cg_SpawnEntityGroupFromTable(arg1: i32, arg2: i32, arg3: i32) -> i32;
        pub fn dota_cg_SpawnEntityListFromTableAsynchronous(arg1: i32, arg2: i32) -> i32;
        pub fn dota_cg_SpawnEntityListFromTableSynchronous(arg1: i32) -> i32;
        pub fn dota_cg_SplineVectors(arg1_x: f32, arg1_y: f32, arg1_z: f32, arg2_x: f32, arg2_y: f32, arg2_z: f32, arg3: f32, out_xyz: *mut f32);
        pub fn dota_cg_StartSoundEvent(arg1_ptr: *const u8, arg1_len: usize, arg2: i32);
        pub fn dota_cg_StartSoundEventReliable(arg1_ptr: *const u8, arg1_len: usize, arg2: i32);
        pub fn dota_cg_StartSoundEventUnreliable(arg1_ptr: *const u8, arg1_len: usize, arg2: i32);
        pub fn dota_cg_StopEffect(arg1: i32, arg2_ptr: *const u8, arg2_len: usize);
        pub fn dota_cg_StopListeningToAllGameEvents(arg1: i32);
        pub fn dota_cg_StopListeningToGameEvent(arg1: i32) -> i32;
        pub fn dota_cg_StopSoundEvent(arg1_ptr: *const u8, arg1_len: usize, arg2: i32);
        pub fn dota_cg_StopSoundOn(arg1_ptr: *const u8, arg1_len: usize, arg2: i32);
        pub fn dota_cg_Time() -> f32;
        pub fn dota_cg_TraceCollideable(arg1: i32) -> i32;
        pub fn dota_cg_TraceHull(arg1: i32) -> i32;
        pub fn dota_cg_TraceLine(arg1: i32) -> i32;
        pub fn dota_cg_UTIL_Remove(arg1: i32);
        pub fn dota_cg_UTIL_RemoveImmediate(arg1: i32);
        pub fn dota_cg_UnitFilter(arg1: i32, arg2: i32, arg3: i32, arg4: i32, arg5: i32) -> i32;
        pub fn dota_cg_UnloadSpawnGroup(arg1_ptr: *const u8, arg1_len: usize);
        pub fn dota_cg_UnloadSpawnGroupByHandle(arg1: i32);
        pub fn dota_cg_UserIDToControllerHScript(arg1: i32) -> i32;
        pub fn dota_cg_VectorToAngles(arg1_x: f32, arg1_y: f32, arg1_z: f32, out_xyz: *mut f32);
        pub fn dota_cg_Warning(arg1_ptr: *const u8, arg1_len: usize);
        pub fn dota_cg_cvar_getf(arg1_ptr: *const u8, arg1_len: usize) -> f32;
        pub fn dota_cg_cvar_setf(arg1_ptr: *const u8, arg1_len: usize, arg2: f32) -> i32;
    }
}

pub mod api {
    use super::raw;
    use crate::entity::Entity;
    use crate::math::Vec3;

    /// Returns the number of degrees difference between two yaw angles.
    ///
    /// VScript: `AngleDiff` (`both`)
    pub fn angle_diff(arg1: f32, arg2: f32) -> f32 { unsafe { raw::dota_cg_AngleDiff(arg1, arg2) } }
    /// Generate a vector given a QAngles.
    ///
    /// VScript: `AnglesToVector` (`both`)
    pub fn angles_to_vector(arg1: Vec3) -> Vec3 { let mut out = [0.0f32; 3]; unsafe { raw::dota_cg_AnglesToVector(arg1.x, arg1.y, arg1.z, out.as_mut_ptr()) }; Vec3::new(out[0], out[1], out[2]) }
    /// VScript: `AppendToLogFile` (`both`)
    pub fn append_to_log_file(arg1: &str, arg2: &str) { unsafe { raw::dota_cg_AppendToLogFile(arg1.as_ptr(), arg1.len(), arg2.as_ptr(), arg2.len()) } }
    /// Compute the closest point on the OBB of an entity.
    ///
    /// VScript: `CalcClosestPointOnEntityOBB` (`both`)
    pub fn calc_closest_point_on_entity_obb(arg1: Entity, arg2: Vec3) -> Vec3 { let mut out = [0.0f32; 3]; unsafe { raw::dota_cg_CalcClosestPointOnEntityOBB(arg1.0, arg2.x, arg2.y, arg2.z, out.as_mut_ptr()) }; Vec3::new(out[0], out[1], out[2]) }
    /// Compute the distance between two entity OBB. A negative return value indicates an input error. A return value of zero indicates that the OBBs are overlapping.
    ///
    /// VScript: `CalcDistanceBetweenEntityOBB` (`both`)
    pub fn calc_distance_between_entity_obb(arg1: Entity, arg2: Entity) -> f32 { unsafe { raw::dota_cg_CalcDistanceBetweenEntityOBB(arg1.0, arg2.0) } }
    /// VScript: `CalcDistanceToLineSegment2D` (`both`)
    pub fn calc_distance_to_line_segment2_d(arg1: Vec3, arg2: Vec3, arg3: Vec3) -> f32 { unsafe { raw::dota_cg_CalcDistanceToLineSegment2D(arg1.x, arg1.y, arg1.z, arg2.x, arg2.y, arg2.z, arg3.x, arg3.y, arg3.z) } }
    /// Create all I/O events for a particular entity.
    ///
    /// VScript: `CancelEntityIOEvents` (`both`)
    pub fn cancel_entity_io_events(arg1: Entity) { unsafe { raw::dota_cg_CancelEntityIOEvents(arg1.0) } }
    /// Pass table - Inputs: entity, effect.
    ///
    /// VScript: `CreateEffect` (`both`)
    pub fn create_effect(arg1: Entity) -> bool { unsafe { raw::dota_cg_CreateEffect(arg1.0) != 0 } }
    /// Create an HTTP request.
    ///
    /// VScript: `CreateHTTPRequest` (`both`)
    pub fn create_http_request(arg1: &str, arg2: &str) -> Entity { Entity(unsafe { raw::dota_cg_CreateHTTPRequest(arg1.as_ptr(), arg1.len(), arg2.as_ptr(), arg2.len()) }) }
    /// Create an HTTP request.
    ///
    /// VScript: `CreateHTTPRequestScriptVM` (`both`)
    pub fn create_http_request_script_vm(arg1: &str, arg2: &str) -> Entity { Entity(unsafe { raw::dota_cg_CreateHTTPRequestScriptVM(arg1.as_ptr(), arg1.len(), arg2.as_ptr(), arg2.len()) }) }
    /// Creates a separate random number stream.
    ///
    /// VScript: `CreateUniformRandomStream` (`both`)
    pub fn create_uniform_random_stream(arg1: i32) -> Entity { Entity(unsafe { raw::dota_cg_CreateUniformRandomStream(arg1) }) }
    /// Cross product between two vectors.
    ///
    /// VScript: `CrossVectors` (`both`)
    pub fn cross_vectors(arg1: Vec3, arg2: Vec3) -> Vec3 { let mut out = [0.0f32; 3]; unsafe { raw::dota_cg_CrossVectors(arg1.x, arg1.y, arg1.z, arg2.x, arg2.y, arg2.z, out.as_mut_ptr()) }; Vec3::new(out[0], out[1], out[2]) }
    /// Breaks in the debugger.
    ///
    /// VScript: `DebugBreak` (`both`)
    pub fn debug_break() { unsafe { raw::dota_cg_DebugBreak() } }
    /// Try to clear all the debug overlay info.
    ///
    /// VScript: `DebugDrawClear` (`both`)
    pub fn debug_draw_clear() { unsafe { raw::dota_cg_DebugDrawClear() } }
    /// Draw text with a line offset.
    ///
    /// VScript: `DebugDrawScreenTextLine` (`both`)
    pub fn debug_draw_screen_text_line(x: f32, y: f32, lineOffset: i32, text: &str, r: i32, g: i32, b: i32, a: i32, duration: f32) { unsafe { raw::dota_cg_DebugDrawScreenTextLine(x, y, lineOffset, text.as_ptr(), text.len(), r, g, b, a, duration) } }
    /// Draw pretty debug text.
    ///
    /// VScript: `DebugScreenTextPretty` (`both`)
    pub fn debug_screen_text_pretty(x: f32, y: f32, lineOffset: i32, text: &str, r: i32, g: i32, b: i32, a: i32, duration: f32, font: &str, size: i32, bBold: bool) { unsafe { raw::dota_cg_DebugScreenTextPretty(x, y, lineOffset, text.as_ptr(), text.len(), r, g, b, a, duration, font.as_ptr(), font.len(), size, if bBold { 1 } else { 0 }) } }
    /// Execute a script (internal).
    ///
    /// VScript: `DoIncludeScript` (`both`)
    pub fn do_include_script(arg1: &str, arg2: Entity) -> bool { unsafe { raw::dota_cg_DoIncludeScript(arg1.as_ptr(), arg1.len(), arg2.0) != 0 } }
    /// Asserts the passed in value. Prints out a message and brings up the assert dialog.
    ///
    /// VScript: `DoScriptAssert` (`both`)
    pub fn do_script_assert(arg1: bool, arg2: &str) { unsafe { raw::dota_cg_DoScriptAssert(if arg1 { 1 } else { 0 }, arg2.as_ptr(), arg2.len()) } }
    /// Play named sound on Entity.
    ///
    /// VScript: `EmitSoundOn` (`both`)
    pub fn emit_sound_on(arg1: &str, arg2: Entity) { unsafe { raw::dota_cg_EmitSoundOn(arg1.as_ptr(), arg1.len(), arg2.0) } }
    /// Play named sound only on the client for the passed in player.
    ///
    /// VScript: `EmitSoundOnClient` (`both`)
    pub fn emit_sound_on_client(arg1: &str, arg2: Entity) { unsafe { raw::dota_cg_EmitSoundOnClient(arg1.as_ptr(), arg1.len(), arg2.0) } }
    /// Turn an entity index integer to an HScript representing that entity's script instance.
    ///
    /// VScript: `EntIndexToHScript` (`both`)
    pub fn ent_index_to_h_script(arg1: i32) -> Entity { Entity(unsafe { raw::dota_cg_EntIndexToHScript(arg1) }) }
    /// Smooth curve decreasing slower as it approaches zero.
    ///
    /// VScript: `ExponentialDecay` (`both`)
    pub fn exponential_decay(arg1: f32, arg2: f32, arg3: f32) -> f32 { unsafe { raw::dota_cg_ExponentialDecay(arg1, arg2, arg3) } }
    /// Fire Entity's Action Input w/no data.
    ///
    /// VScript: `FireEntityIOInputNameOnly` (`both`)
    pub fn fire_entity_io_input_name_only(arg1: Entity, arg2: &str) { unsafe { raw::dota_cg_FireEntityIOInputNameOnly(arg1.0, arg2.as_ptr(), arg2.len()) } }
    /// Fire Entity's Action Input with passed String - you own the memory.
    ///
    /// VScript: `FireEntityIOInputString` (`both`)
    pub fn fire_entity_io_input_string(arg1: Entity, arg2: &str, arg3: &str) { unsafe { raw::dota_cg_FireEntityIOInputString(arg1.0, arg2.as_ptr(), arg2.len(), arg3.as_ptr(), arg3.len()) } }
    /// Fire Entity's Action Input with passed Vector - you own the memory.
    ///
    /// VScript: `FireEntityIOInputVec` (`both`)
    pub fn fire_entity_io_input_vec(arg1: Entity, arg2: &str, arg3: Vec3) { unsafe { raw::dota_cg_FireEntityIOInputVec(arg1.0, arg2.as_ptr(), arg2.len(), arg3.x, arg3.y, arg3.z) } }
    /// Fire a game event.
    ///
    /// VScript: `FireGameEvent` (`both`)
    pub fn fire_game_event(arg1: &str, arg2: Entity) { unsafe { raw::dota_cg_FireGameEvent(arg1.as_ptr(), arg1.len(), arg2.0) } }
    /// Fire a game event without broadcasting to the client.
    ///
    /// VScript: `FireGameEventLocal` (`both`)
    pub fn fire_game_event_local(arg1: &str, arg2: Entity) { unsafe { raw::dota_cg_FireGameEventLocal(arg1.as_ptr(), arg1.len(), arg2.0) } }
    /// Get the time spent on the server in the last frame.
    ///
    /// VScript: `FrameTime` (`both`)
    pub fn frame_time() -> f32 { unsafe { raw::dota_cg_FrameTime() } }
    /// Returns the currently active spawn group handle.
    ///
    /// VScript: `GetActiveSpawnGroupHandle` (`both`)
    pub fn get_active_spawn_group_handle() -> i32 { unsafe { raw::dota_cg_GetActiveSpawnGroupHandle() } }
    /// Returns the engines current frame count.
    ///
    /// VScript: `GetFrameCount` (`both`)
    pub fn get_frame_count() -> i32 { unsafe { raw::dota_cg_GetFrameCount() } }
    /// Get the local player on a listen server.
    ///
    /// VScript: `GetListenServerHost` (`both`)
    pub fn get_listen_server_host() -> Entity { Entity(unsafe { raw::dota_cg_GetListenServerHost() }) }
    /// Get the local player ID.
    ///
    /// VScript: `GetLocalPlayerID` (`client`)
    pub fn get_local_player_id() -> i32 { unsafe { raw::dota_cg_GetLocalPlayerID() } }
    /// Get the local player team.
    ///
    /// VScript: `GetLocalPlayerTeam` (`client`)
    pub fn get_local_player_team(arg1: i32) -> i32 { unsafe { raw::dota_cg_GetLocalPlayerTeam(arg1) } }
    /// Get the longest delay for all events attached to an output.
    ///
    /// VScript: `GetMaxOutputDelay` (`both`)
    pub fn get_max_output_delay(arg1: Entity, arg2: &str) -> f32 { unsafe { raw::dota_cg_GetMaxOutputDelay(arg1.0, arg2.as_ptr(), arg2.len()) } }
    /// Get Angular Velocity for VPHYS or normal object. Returns a vector of the axis of rotation, multiplied by the degrees of rotation per second.
    ///
    /// VScript: `GetPhysAngularVelocity` (`both`)
    pub fn get_phys_angular_velocity(arg1: Entity) -> Vec3 { let mut out = [0.0f32; 3]; unsafe { raw::dota_cg_GetPhysAngularVelocity(arg1.0, out.as_mut_ptr()) }; Vec3::new(out[0], out[1], out[2]) }
    /// Get Velocity for VPHYS or normal object.
    ///
    /// VScript: `GetPhysVelocity` (`both`)
    pub fn get_phys_velocity(arg1: Entity) -> Vec3 { let mut out = [0.0f32; 3]; unsafe { raw::dota_cg_GetPhysVelocity(arg1.0, out.as_mut_ptr()) }; Vec3::new(out[0], out[1], out[2]) }
    /// VScript: `InitLogFile` (`both`)
    pub fn init_log_file(arg1: &str, arg2: &str) { unsafe { raw::dota_cg_InitLogFile(arg1.as_ptr(), arg1.len(), arg2.as_ptr(), arg2.len()) } }
    /// Returns true if this is lua running from the client.dll.
    ///
    /// VScript: `IsClient` (`both`)
    pub fn is_client() -> bool { unsafe { raw::dota_cg_IsClient() != 0 } }
    /// Returns true if this server is a dedicated server.
    ///
    /// VScript: `IsDedicatedServer` (`both`)
    pub fn is_dedicated_server() -> bool { unsafe { raw::dota_cg_IsDedicatedServer() != 0 } }
    /// Returns true if whatever alt is remapped to is pressed.
    ///
    /// VScript: `IsDotaAltPressed` (`client`)
    pub fn is_dota_alt_pressed() -> bool { unsafe { raw::dota_cg_IsDotaAltPressed() != 0 } }
    /// Returns true if whatever ctrl is remapped to is pressed.
    ///
    /// VScript: `IsDotaCtrlPressed` (`client`)
    pub fn is_dota_ctrl_pressed() -> bool { unsafe { raw::dota_cg_IsDotaCtrlPressed() != 0 } }
    /// Returns true if this is lua running within tools mode.
    ///
    /// VScript: `IsInToolsMode` (`both`)
    pub fn is_in_tools_mode() -> bool { unsafe { raw::dota_cg_IsInToolsMode() != 0 } }
    /// Returns true if the entity is valid and marked for deletion.
    ///
    /// VScript: `IsMarkedForDeletion` (`both`)
    pub fn is_marked_for_deletion(arg1: Entity) -> bool { unsafe { raw::dota_cg_IsMarkedForDeletion(arg1.0) != 0 } }
    /// Returns true if this is lua running from the server.dll.
    ///
    /// VScript: `IsServer` (`both`)
    pub fn is_server() -> bool { unsafe { raw::dota_cg_IsServer() != 0 } }
    /// Checks to see if the given hScript is a valid entity.
    ///
    /// VScript: `IsValidEntity` (`both`)
    pub fn is_valid_entity(arg1: Entity) -> bool { unsafe { raw::dota_cg_IsValidEntity(arg1.0) != 0 } }
    /// Lerp between two vectors by a float factor returning new vector.
    ///
    /// VScript: `LerpVectors` (`both`)
    pub fn lerp_vectors(arg1: Vec3, arg2: Vec3, arg3: f32) -> Vec3 { let mut out = [0.0f32; 3]; unsafe { raw::dota_cg_LerpVectors(arg1.x, arg1.y, arg1.z, arg2.x, arg2.y, arg2.z, arg3, out.as_mut_ptr()) }; Vec3::new(out[0], out[1], out[2]) }
    /// Link a lua-defined modifier with the associated class.
    ///
    /// VScript: `LinkLuaModifier` (`both`)
    pub fn link_lua_modifier(arg1: &str, arg2: &str, arg3: i32) { unsafe { raw::dota_cg_LinkLuaModifier(arg1.as_ptr(), arg1.len(), arg2.as_ptr(), arg2.len(), arg3) } }
    /// Register as a listener for a game event from script.
    ///
    /// VScript: `ListenToGameEvent` (`both`)
    pub fn listen_to_game_event(arg1: &str, arg2: Entity, arg3: Entity) -> i32 { unsafe { raw::dota_cg_ListenToGameEvent(arg1.as_ptr(), arg1.len(), arg2.0, arg3.0) } }
    /// Checks to see if the given hScript is a valid entity.
    ///
    /// VScript: `MakeStringToken` (`both`)
    pub fn make_string_token(arg1: &str) -> i32 { unsafe { raw::dota_cg_MakeStringToken(arg1.as_ptr(), arg1.len()) } }
    /// Triggers the creation of entities in a manually-completed spawn group.
    ///
    /// VScript: `ManuallyTriggerSpawnGroupCompletion` (`both`)
    pub fn manually_trigger_spawn_group_completion(arg1: i32) { unsafe { raw::dota_cg_ManuallyTriggerSpawnGroupCompletion(arg1) } }
    /// Print a message.
    ///
    /// VScript: `Msg` (`both`)
    pub fn msg(arg1: &str) { unsafe { raw::dota_cg_Msg(arg1.as_ptr(), arg1.len()) } }
    /// Get the current float time from the engine.
    ///
    /// VScript: `Plat_FloatTime` (`both`)
    pub fn plat_float_time() -> f32 { unsafe { raw::dota_cg_Plat_FloatTime() } }
    /// Get a script instance of a player by index.
    ///
    /// VScript: `PlayerInstanceFromIndex` (`both`)
    pub fn player_instance_from_index(arg1: i32) -> Entity { Entity(unsafe { raw::dota_cg_PlayerInstanceFromIndex(arg1) }) }
    /// Precache an entity from KeyValues in table.
    ///
    /// VScript: `PrecacheEntityFromTable` (`both`)
    pub fn precache_entity_from_table(arg1: &str, arg2: Entity, arg3: Entity) { unsafe { raw::dota_cg_PrecacheEntityFromTable(arg1.as_ptr(), arg1.len(), arg2.0, arg3.0) } }
    /// Precache a list of entity KeyValues tables.
    ///
    /// VScript: `PrecacheEntityListFromTable` (`both`)
    pub fn precache_entity_list_from_table(arg1: Entity, arg2: Entity) { unsafe { raw::dota_cg_PrecacheEntityListFromTable(arg1.0, arg2.0) } }
    /// Print a console message with a linked console command.
    ///
    /// VScript: `PrintLinkedConsoleMessage` (`both`)
    pub fn print_linked_console_message(arg1: &str, arg2: &str) { unsafe { raw::dota_cg_PrintLinkedConsoleMessage(arg1.as_ptr(), arg1.len(), arg2.as_ptr(), arg2.len()) } }
    /// Spherical lerp of angle from-&gt;to based on time.
    ///
    /// VScript: `QSlerp` (`both`)
    pub fn q_slerp(arg1: Vec3, arg2: Vec3, arg3: f32) -> Vec3 { let mut out = [0.0f32; 3]; unsafe { raw::dota_cg_QSlerp(arg1.x, arg1.y, arg1.z, arg2.x, arg2.y, arg2.z, arg3, out.as_mut_ptr()) }; Vec3::new(out[0], out[1], out[2]) }
    /// Generate a random floating point number within a range, inclusive.
    ///
    /// VScript: `RandomFloatWrapper` (`both`)
    pub fn random_float_wrapper(arg1: f32, arg2: f32) -> f32 { unsafe { raw::dota_cg_RandomFloatWrapper(arg1, arg2) } }
    /// Get a random int within a range.
    ///
    /// VScript: `RandomInt` (`both`)
    pub fn random_int(arg1: i32, arg2: i32) -> i32 { unsafe { raw::dota_cg_RandomInt(arg1, arg2) } }
    /// Create a C proxy for a script-based spawn group filter.
    ///
    /// VScript: `RegisterSpawnGroupFilterProxy` (`both`)
    pub fn register_spawn_group_filter_proxy(arg1: &str) { unsafe { raw::dota_cg_RegisterSpawnGroupFilterProxy(arg1.as_ptr(), arg1.len()) } }
    /// Reloads the MotD file.
    ///
    /// VScript: `ReloadMOTD` (`both`)
    pub fn reload_motd() { unsafe { raw::dota_cg_ReloadMOTD() } }
    /// Remove the C proxy for a script-based spawn group filter.
    ///
    /// VScript: `RemoveSpawnGroupFilterProxy` (`both`)
    pub fn remove_spawn_group_filter_proxy(arg1: &str) { unsafe { raw::dota_cg_RemoveSpawnGroupFilterProxy(arg1.as_ptr(), arg1.len()) } }
    /// Rotate a QAngle by another QAngle.
    ///
    /// VScript: `RotateOrientation` (`both`)
    pub fn rotate_orientation(arg1: Vec3, arg2: Vec3) -> Vec3 { let mut out = [0.0f32; 3]; unsafe { raw::dota_cg_RotateOrientation(arg1.x, arg1.y, arg1.z, arg2.x, arg2.y, arg2.z, out.as_mut_ptr()) }; Vec3::new(out[0], out[1], out[2]) }
    /// Find the delta between two QAngles.
    ///
    /// VScript: `RotationDelta` (`both`)
    pub fn rotation_delta(arg1: Vec3, arg2: Vec3) -> Vec3 { let mut out = [0.0f32; 3]; unsafe { raw::dota_cg_RotationDelta(arg1.x, arg1.y, arg1.z, arg2.x, arg2.y, arg2.z, out.as_mut_ptr()) }; Vec3::new(out[0], out[1], out[2]) }
    /// Converts delta QAngle to an angular velocity Vector.
    ///
    /// VScript: `RotationDeltaAsAngularVelocity` (`both`)
    pub fn rotation_delta_as_angular_velocity(arg1: Vec3, arg2: Vec3) -> Vec3 { let mut out = [0.0f32; 3]; unsafe { raw::dota_cg_RotationDeltaAsAngularVelocity(arg1.x, arg1.y, arg1.z, arg2.x, arg2.y, arg2.z, out.as_mut_ptr()) }; Vec3::new(out[0], out[1], out[2]) }
    /// Get a random float within a range.
    ///
    /// VScript: `Script_RandomFloat` (`both`)
    pub fn script_random_float(arg1: f32, arg2: f32) -> f32 { unsafe { raw::dota_cg_Script_RandomFloat(arg1, arg2) } }
    /// Send a string to the console as a client command.
    ///
    /// VScript: `SendToConsole` (`both`)
    pub fn send_to_console(arg1: &str) { unsafe { raw::dota_cg_SendToConsole(arg1.as_ptr(), arg1.len()) } }
    /// Sets an opvar value for all players.
    ///
    /// VScript: `SetOpvarFloatAll` (`both`)
    pub fn set_opvar_float_all(arg1: &str, arg2: &str, arg3: &str, arg4: f32) { unsafe { raw::dota_cg_SetOpvarFloatAll(arg1.as_ptr(), arg1.len(), arg2.as_ptr(), arg2.len(), arg3.as_ptr(), arg3.len(), arg4) } }
    /// Sets an opvar value for a single player.
    ///
    /// VScript: `SetOpvarFloatPlayer` (`both`)
    pub fn set_opvar_float_player(arg1: &str, arg2: &str, arg3: &str, arg4: f32, arg5: Entity) { unsafe { raw::dota_cg_SetOpvarFloatPlayer(arg1.as_ptr(), arg1.len(), arg2.as_ptr(), arg2.len(), arg3.as_ptr(), arg3.len(), arg4, arg5.0) } }
    /// Set Angular Velocity for VPHYS or normal object, from a vector of the axis of rotation, multiplied by the degrees of rotation per second.
    ///
    /// VScript: `SetPhysAngularVelocity` (`both`)
    pub fn set_phys_angular_velocity(arg1: Entity, arg2: Vec3) { unsafe { raw::dota_cg_SetPhysAngularVelocity(arg1.0, arg2.x, arg2.y, arg2.z) } }
    /// Set the current quest name.
    ///
    /// VScript: `SetQuestName` (`both`)
    pub fn set_quest_name(arg1: &str) { unsafe { raw::dota_cg_SetQuestName(arg1.as_ptr(), arg1.len()) } }
    /// Set the current quest phase.
    ///
    /// VScript: `SetQuestPhase` (`both`)
    pub fn set_quest_phase(arg1: i32) { unsafe { raw::dota_cg_SetQuestPhase(arg1) } }
    /// Set rendering on/off for an ehandle.
    ///
    /// VScript: `SetRenderingEnabled` (`both`)
    pub fn set_rendering_enabled(arg1: Entity, arg2: bool) { unsafe { raw::dota_cg_SetRenderingEnabled(arg1.0, if arg2 { 1 } else { 0 }) } }
    /// Asynchronously spawns a single entity from a table.
    ///
    /// VScript: `SpawnEntityFromTableAsynchronous` (`both`)
    pub fn spawn_entity_from_table_asynchronous(arg1: &str, arg2: Entity, arg3: Entity, arg4: Entity) { unsafe { raw::dota_cg_SpawnEntityFromTableAsynchronous(arg1.as_ptr(), arg1.len(), arg2.0, arg3.0, arg4.0) } }
    /// Synchronously spawns a single entity from a table.
    ///
    /// VScript: `SpawnEntityFromTableSynchronous` (`both`)
    pub fn spawn_entity_from_table_synchronous(arg1: &str, arg2: Entity) -> Entity { Entity(unsafe { raw::dota_cg_SpawnEntityFromTableSynchronous(arg1.as_ptr(), arg1.len(), arg2.0) }) }
    /// Hierarchically spawn an entity group from a set of spawn tables.
    ///
    /// VScript: `SpawnEntityGroupFromTable` (`both`)
    pub fn spawn_entity_group_from_table(arg1: Entity, arg2: bool, arg3: Entity) -> bool { unsafe { raw::dota_cg_SpawnEntityGroupFromTable(arg1.0, if arg2 { 1 } else { 0 }, arg3.0) != 0 } }
    /// Asynchronously spawn an entity group from a list of spawn tables. A callback will be triggered when the spawning is complete.
    ///
    /// VScript: `SpawnEntityListFromTableAsynchronous` (`both`)
    pub fn spawn_entity_list_from_table_asynchronous(arg1: Entity, arg2: Entity) -> i32 { unsafe { raw::dota_cg_SpawnEntityListFromTableAsynchronous(arg1.0, arg2.0) } }
    /// Synchronously spawn an entity group from a list of spawn tables.
    ///
    /// VScript: `SpawnEntityListFromTableSynchronous` (`both`)
    pub fn spawn_entity_list_from_table_synchronous(arg1: Entity) -> Entity { Entity(unsafe { raw::dota_cg_SpawnEntityListFromTableSynchronous(arg1.0) }) }
    /// Very basic interpolation of v0 to v1 over t on [0,1].
    ///
    /// VScript: `SplineVectors` (`both`)
    pub fn spline_vectors(arg1: Vec3, arg2: Vec3, arg3: f32) -> Vec3 { let mut out = [0.0f32; 3]; unsafe { raw::dota_cg_SplineVectors(arg1.x, arg1.y, arg1.z, arg2.x, arg2.y, arg2.z, arg3, out.as_mut_ptr()) }; Vec3::new(out[0], out[1], out[2]) }
    /// Start a sound event.
    ///
    /// VScript: `StartSoundEvent` (`both`)
    pub fn start_sound_event(arg1: &str, arg2: Entity) { unsafe { raw::dota_cg_StartSoundEvent(arg1.as_ptr(), arg1.len(), arg2.0) } }
    /// Start a sound event with reliable delivery.
    ///
    /// VScript: `StartSoundEventReliable` (`both`)
    pub fn start_sound_event_reliable(arg1: &str, arg2: Entity) { unsafe { raw::dota_cg_StartSoundEventReliable(arg1.as_ptr(), arg1.len(), arg2.0) } }
    /// Start a sound event with optional delivery.
    ///
    /// VScript: `StartSoundEventUnreliable` (`both`)
    pub fn start_sound_event_unreliable(arg1: &str, arg2: Entity) { unsafe { raw::dota_cg_StartSoundEventUnreliable(arg1.as_ptr(), arg1.len(), arg2.0) } }
    /// Pass entity and effect name.
    ///
    /// VScript: `StopEffect` (`both`)
    pub fn stop_effect(arg1: Entity, arg2: &str) { unsafe { raw::dota_cg_StopEffect(arg1.0, arg2.as_ptr(), arg2.len()) } }
    /// Stop listening to all game events within a specific context.
    ///
    /// VScript: `StopListeningToAllGameEvents` (`both`)
    pub fn stop_listening_to_all_game_events(arg1: Entity) { unsafe { raw::dota_cg_StopListeningToAllGameEvents(arg1.0) } }
    /// Stop listening to a particular game event.
    ///
    /// VScript: `StopListeningToGameEvent` (`both`)
    pub fn stop_listening_to_game_event(arg1: i32) -> bool { unsafe { raw::dota_cg_StopListeningToGameEvent(arg1) != 0 } }
    /// Stops a sound event with optional delivery.
    ///
    /// VScript: `StopSoundEvent` (`both`)
    pub fn stop_sound_event(arg1: &str, arg2: Entity) { unsafe { raw::dota_cg_StopSoundEvent(arg1.as_ptr(), arg1.len(), arg2.0) } }
    /// Stop named sound on Entity.
    ///
    /// VScript: `StopSoundOn` (`both`)
    pub fn stop_sound_on(arg1: &str, arg2: Entity) { unsafe { raw::dota_cg_StopSoundOn(arg1.as_ptr(), arg1.len(), arg2.0) } }
    /// Get the current server time.
    ///
    /// VScript: `Time` (`both`)
    pub fn time() -> f32 { unsafe { raw::dota_cg_Time() } }
    /// VScript: `TraceCollideable` (`both`)
    pub fn trace_collideable(arg1: Entity) -> bool { unsafe { raw::dota_cg_TraceCollideable(arg1.0) != 0 } }
    /// VScript: `TraceHull` (`both`)
    pub fn trace_hull(arg1: Entity) -> bool { unsafe { raw::dota_cg_TraceHull(arg1.0) != 0 } }
    /// VScript: `TraceLine` (`both`)
    pub fn trace_line(arg1: Entity) -> bool { unsafe { raw::dota_cg_TraceLine(arg1.0) != 0 } }
    /// Removes the specified entity.
    ///
    /// VScript: `UTIL_Remove` (`both`)
    pub fn util_remove(arg1: Entity) { unsafe { raw::dota_cg_UTIL_Remove(arg1.0) } }
    /// Immediately removes the specified entity.
    ///
    /// VScript: `UTIL_RemoveImmediate` (`both`)
    pub fn util_remove_immediate(arg1: Entity) { unsafe { raw::dota_cg_UTIL_RemoveImmediate(arg1.0) } }
    /// Check if a unit passes a set of filters.
    ///
    /// VScript: `UnitFilter` (`both`)
    pub fn unit_filter(arg1: Entity, arg2: i32, arg3: i32, arg4: i32, arg5: i32) -> i32 { unsafe { raw::dota_cg_UnitFilter(arg1.0, arg2, arg3, arg4, arg5) } }
    /// Unload a spawn group by name.
    ///
    /// VScript: `UnloadSpawnGroup` (`both`)
    pub fn unload_spawn_group(arg1: &str) { unsafe { raw::dota_cg_UnloadSpawnGroup(arg1.as_ptr(), arg1.len()) } }
    /// Unload a spawn group by handle.
    ///
    /// VScript: `UnloadSpawnGroupByHandle` (`both`)
    pub fn unload_spawn_group_by_handle(arg1: i32) { unsafe { raw::dota_cg_UnloadSpawnGroupByHandle(arg1) } }
    /// Turn a userid integer (typically, fields named 'userid' in game events) to an HScript representing the associated player controller's script instance.
    ///
    /// VScript: `UserIDToControllerHScript` (`both`)
    pub fn user_id_to_controller_h_script(arg1: i32) -> Entity { Entity(unsafe { raw::dota_cg_UserIDToControllerHScript(arg1) }) }
    /// Get Qangles (with no roll) for a Vector.
    ///
    /// VScript: `VectorToAngles` (`both`)
    pub fn vector_to_angles(arg1: Vec3) -> Vec3 { let mut out = [0.0f32; 3]; unsafe { raw::dota_cg_VectorToAngles(arg1.x, arg1.y, arg1.z, out.as_mut_ptr()) }; Vec3::new(out[0], out[1], out[2]) }
    /// Print a warning.
    ///
    /// VScript: `Warning` (`both`)
    pub fn warning(arg1: &str) { unsafe { raw::dota_cg_Warning(arg1.as_ptr(), arg1.len()) } }
    /// Gets the value of the given cvar, as a float.
    ///
    /// VScript: `cvar_getf` (`both`)
    pub fn cvar_getf(arg1: &str) -> f32 { unsafe { raw::dota_cg_cvar_getf(arg1.as_ptr(), arg1.len()) } }
    /// Sets the value of the given cvar, as a float.
    ///
    /// VScript: `cvar_setf` (`both`)
    pub fn cvar_setf(arg1: &str, arg2: f32) -> bool { unsafe { raw::dota_cg_cvar_setf(arg1.as_ptr(), arg1.len(), arg2) != 0 } }
}

impl crate::entity::Entity {
    /// Add linear and angular velocity to the physics object.
    ///
    /// VScript: `CBodyComponent:AddVelocity` (`both`)
    pub fn add_velocity(self, arg1: Vec3, arg2: Vec3) { unsafe { raw::dota_cm_CBodyComponent_AddVelocity(self.0, arg1.x, arg1.y, arg1.z, arg2.x, arg2.y, arg2.z) } }
    /// Detach from its parent.
    ///
    /// VScript: `CBodyComponent:DetachFromParent` (`both`)
    pub fn detach_from_parent(self) { unsafe { raw::dota_cm_CBodyComponent_DetachFromParent(self.0) } }
    /// Is attached to parent.
    ///
    /// VScript: `CBodyComponent:IsAttachedToParent` (`both`)
    pub fn is_attached_to_parent(self) -> bool { unsafe { raw::dota_cm_CBodyComponent_IsAttachedToParent(self.0) != 0 } }
    /// VScript: `CBodyComponent:SetAngularVelocity` (`both`)
    pub fn set_angular_velocity(self, arg1: Vec3) { unsafe { raw::dota_cm_CBodyComponent_SetAngularVelocity(self.0, arg1.x, arg1.y, arg1.z) } }
    /// VScript: `CBodyComponent:SetVelocity` (`both`)
    pub fn set_velocity(self, arg1: Vec3) { unsafe { raw::dota_cm_CBodyComponent_SetVelocity(self.0, arg1.x, arg1.y, arg1.z) } }
    /// Get the hero ID given the hero name.
    ///
    /// VScript: `CDOTAGameManager:GetHeroIDByName` (`both`)
    pub fn get_hero_id_by_name(self, arg1: &str) -> i32 { unsafe { raw::dota_cm_CDOTAGameManager_GetHeroIDByName(self.0, arg1.as_ptr(), arg1.len()) } }
    /// Returns the difficulty level of the custom game mode.
    ///
    /// VScript: `CDOTAGameRules:GetCustomGameDifficulty` (`both`)
    pub fn get_custom_game_difficulty(self) -> i32 { unsafe { raw::dota_cm_CDOTAGameRules_GetCustomGameDifficulty(self.0) } }
    /// Returns the actual DOTA in-game clock time.
    ///
    /// VScript: `CDOTAGameRules:GetDOTATime` (`both`)
    pub fn get_dota_time(self, arg1: bool, arg2: bool) -> f32 { unsafe { raw::dota_cm_CDOTAGameRules_GetDOTATime(self.0, if arg1 { 1 } else { 0 }, if arg2 { 1 } else { 0 }) } }
    /// Returns difficulty level of the custom game mode.
    ///
    /// VScript: `CDOTAGameRules:GetDifficulty` (`both`)
    pub fn get_difficulty(self) -> i32 { unsafe { raw::dota_cm_CDOTAGameRules_GetDifficulty(self.0) } }
    /// Returns the number of seconds elapsed since the last frame was renderered. This time doesn't count up when the game is paused.
    ///
    /// VScript: `CDOTAGameRules:GetGameFrameTime` (`both`)
    pub fn get_game_frame_time(self) -> f32 { unsafe { raw::dota_cm_CDOTAGameRules_GetGameFrameTime(self.0) } }
    /// Returns the number of seconds elapsed since map start. This time doesn't count up when the game is paused.
    ///
    /// VScript: `CDOTAGameRules:GetGameTime` (`both`)
    pub fn get_game_time(self) -> f32 { unsafe { raw::dota_cm_CDOTAGameRules_GetGameTime(self.0) } }
    /// Get the time it takes to add a new item to stock.
    ///
    /// VScript: `CDOTAGameRules:GetIetmStockDuration` (`both`)
    pub fn get_ietm_stock_duration(self, arg1: i32, arg2: &str, arg3: i32) -> f32 { unsafe { raw::dota_cm_CDOTAGameRules_GetIetmStockDuration(self.0, arg1, arg2.as_ptr(), arg2.len(), arg3) } }
    /// Get the stock count of the item.
    ///
    /// VScript: `CDOTAGameRules:GetItemStockCount` (`both`)
    pub fn get_item_stock_count(self, arg1: i32, arg2: &str, arg3: i32) -> i32 { unsafe { raw::dota_cm_CDOTAGameRules_GetItemStockCount(self.0, arg1, arg2.as_ptr(), arg2.len(), arg3) } }
    /// Get the time an item will be added to stock.
    ///
    /// VScript: `CDOTAGameRules:GetItemStockTime` (`both`)
    pub fn get_item_stock_time(self, arg1: i32, arg2: &str, arg3: i32) -> f32 { unsafe { raw::dota_cm_CDOTAGameRules_GetItemStockTime(self.0, arg1, arg2.as_ptr(), arg2.len(), arg3) } }
    /// Gets the extra offset to initial neutral creep spawn delay.
    ///
    /// VScript: `CDOTAGameRules:GetNeutralInitialSpawnOffset` (`both`)
    pub fn get_neutral_initial_spawn_offset(self) -> f32 { unsafe { raw::dota_cm_CDOTAGameRules_GetNeutralInitialSpawnOffset(self.0) } }
    /// Get Weather Wind Direction Vector.
    ///
    /// VScript: `CDOTAGameRules:GetWeatherWindDirection` (`both`)
    pub fn get_weather_wind_direction(self) -> Vec3 { let mut out = [0.0f32; 3]; unsafe { raw::dota_cm_CDOTAGameRules_GetWeatherWindDirection(self.0, out.as_mut_ptr()) }; Vec3::new(out[0], out[1], out[2]) }
    /// Are cheats enabled on the server.
    ///
    /// VScript: `CDOTAGameRules:IsCheatMode` (`both`)
    pub fn is_cheat_mode(self) -> bool { unsafe { raw::dota_cm_CDOTAGameRules_IsCheatMode(self.0) != 0 } }
    /// VScript: `CDOTAGameRules:IsDev` (`both`)
    pub fn is_dev(self) -> bool { unsafe { raw::dota_cm_CDOTAGameRules_IsDev(self.0) != 0 } }
    /// Is the hero not blacklisted, and is it either whitelisted or the whitelist is empty?
    ///
    /// VScript: `CDOTAGameRules:IsHeroEnabledViaLists` (`both`)
    pub fn is_hero_enabled_via_lists(self, arg1: &str) -> bool { unsafe { raw::dota_cm_CDOTAGameRules_IsHeroEnabledViaLists(self.0, arg1.as_ptr(), arg1.len()) != 0 } }
    /// Are blacklisted heroes hidden, or just dimmed, in hero picking?
    ///
    /// VScript: `CDOTAGameRules:ShouldHideBlacklistedHeroes` (`both`)
    pub fn should_hide_blacklisted_heroes(self) -> bool { unsafe { raw::dota_cm_CDOTAGameRules_ShouldHideBlacklistedHeroes(self.0) != 0 } }
    /// Get the current Gamerules state.
    ///
    /// VScript: `CDOTAGameRules:State_Get` (`both`)
    pub fn state_get(self) -> i32 { unsafe { raw::dota_cm_CDOTAGameRules_State_Get(self.0) } }
    /// VScript: `CDOTA_Buff:AddParticle` (`both`)
    pub fn add_particle(self, i: i32, bDestroyImmediately: bool, bStatusEffect: bool, iPriority: i32, bHeroEffect: bool, bOverheadEffect: bool) { unsafe { raw::dota_cm_CDOTA_Buff_AddParticle(self.0, i, if bDestroyImmediately { 1 } else { 0 }, if bStatusEffect { 1 } else { 0 }, iPriority, if bHeroEffect { 1 } else { 0 }, if bOverheadEffect { 1 } else { 0 }) } }
    /// VScript: `CDOTA_Buff:CheckStateToTable` (`both`)
    pub fn check_state_to_table(self, table: Entity) { unsafe { raw::dota_cm_CDOTA_Buff_CheckStateToTable(self.0, table.0) } }
    /// Decrease this modifier's stack count by 1.
    ///
    /// VScript: `CDOTA_Buff:DecrementStackCount` (`both`)
    pub fn decrement_stack_count(self) { unsafe { raw::dota_cm_CDOTA_Buff_DecrementStackCount(self.0) } }
    /// Run all associated destroy functions, then remove the modifier.
    ///
    /// VScript: `CDOTA_Buff:Destroy` (`both`)
    pub fn destroy(self) { unsafe { raw::dota_cm_CDOTA_Buff_Destroy(self.0) } }
    /// VScript: `CDOTA_Buff:DestroyOnExpire` (`both`)
    pub fn destroy_on_expire(self) -> bool { unsafe { raw::dota_cm_CDOTA_Buff_DestroyOnExpire(self.0) != 0 } }
    /// Run all associated refresh functions on this modifier as if it was re-applied.
    ///
    /// VScript: `CDOTA_Buff:ForceRefresh` (`both`)
    pub fn force_refresh(self) { unsafe { raw::dota_cm_CDOTA_Buff_ForceRefresh(self.0) } }
    /// Get the ability that generated the modifier.
    ///
    /// VScript: `CDOTA_Buff:GetAbility` (`both`)
    pub fn get_ability(self) -> Entity { Entity(unsafe { raw::dota_cm_CDOTA_Buff_GetAbility(self.0) }) }
    /// Returns aura stickiness (default 0.5).
    ///
    /// VScript: `CDOTA_Buff:GetAuraDuration` (`both`)
    pub fn get_aura_duration(self) -> f32 { unsafe { raw::dota_cm_CDOTA_Buff_GetAuraDuration(self.0) } }
    /// Returns the owner of the aura modifier, that applied this modifier. Always `nil` on the client.
    ///
    /// VScript: `CDOTA_Buff:GetAuraOwner` (`both`)
    pub fn get_aura_owner(self) -> Entity { Entity(unsafe { raw::dota_cm_CDOTA_Buff_GetAuraOwner(self.0) }) }
    /// Get the owner of the ability responsible for the modifier.
    ///
    /// VScript: `CDOTA_Buff:GetCaster` (`both`)
    pub fn get_caster(self) -> Entity { Entity(unsafe { raw::dota_cm_CDOTA_Buff_GetCaster(self.0) }) }
    /// VScript: `CDOTA_Buff:GetCreationTime` (`both`)
    pub fn get_creation_time(self) -> f32 { unsafe { raw::dota_cm_CDOTA_Buff_GetCreationTime(self.0) } }
    /// VScript: `CDOTA_Buff:GetDieTime` (`both`)
    pub fn get_die_time(self) -> f32 { unsafe { raw::dota_cm_CDOTA_Buff_GetDieTime(self.0) } }
    /// VScript: `CDOTA_Buff:GetDuration` (`both`)
    pub fn get_duration(self) -> f32 { unsafe { raw::dota_cm_CDOTA_Buff_GetDuration(self.0) } }
    /// VScript: `CDOTA_Buff:GetElapsedTime` (`both`)
    pub fn get_elapsed_time(self) -> f32 { unsafe { raw::dota_cm_CDOTA_Buff_GetElapsedTime(self.0) } }
    /// VScript: `CDOTA_Buff:GetLastAppliedTime` (`both`)
    pub fn get_last_applied_time(self) -> f32 { unsafe { raw::dota_cm_CDOTA_Buff_GetLastAppliedTime(self.0) } }
    /// Get the unit the modifier is parented to.
    ///
    /// VScript: `CDOTA_Buff:GetParent` (`both`)
    pub fn get_parent(self) -> Entity { Entity(unsafe { raw::dota_cm_CDOTA_Buff_GetParent(self.0) }) }
    /// VScript: `CDOTA_Buff:GetRemainingTime` (`both`)
    pub fn get_remaining_time(self) -> f32 { unsafe { raw::dota_cm_CDOTA_Buff_GetRemainingTime(self.0) } }
    /// VScript: `CDOTA_Buff:GetSerialNumber` (`both`)
    pub fn get_serial_number(self) -> i32 { unsafe { raw::dota_cm_CDOTA_Buff_GetSerialNumber(self.0) } }
    /// VScript: `CDOTA_Buff:GetStackCount` (`both`)
    pub fn get_stack_count(self) -> i32 { unsafe { raw::dota_cm_CDOTA_Buff_GetStackCount(self.0) } }
    /// VScript: `CDOTA_Buff:HasFunction` (`both`)
    pub fn has_function(self, iFunction: i32) -> bool { unsafe { raw::dota_cm_CDOTA_Buff_HasFunction(self.0, iFunction) != 0 } }
    /// Increase this modifier's stack count by 1.
    ///
    /// VScript: `CDOTA_Buff:IncrementStackCount` (`both`)
    pub fn increment_stack_count(self) { unsafe { raw::dota_cm_CDOTA_Buff_IncrementStackCount(self.0) } }
    /// VScript: `CDOTA_Buff:IsDebuff` (`both`)
    pub fn is_debuff(self) -> bool { unsafe { raw::dota_cm_CDOTA_Buff_IsDebuff(self.0) != 0 } }
    /// VScript: `CDOTA_Buff:IsHexDebuff` (`both`)
    pub fn is_hex_debuff(self) -> bool { unsafe { raw::dota_cm_CDOTA_Buff_IsHexDebuff(self.0) != 0 } }
    /// VScript: `CDOTA_Buff:IsStunDebuff` (`both`)
    pub fn is_stun_debuff(self) -> bool { unsafe { raw::dota_cm_CDOTA_Buff_IsStunDebuff(self.0) != 0 } }
    /// VScript: `CDOTA_Buff:SetDuration` (`both`)
    pub fn set_duration(self, flDuration: f32, bInformClient: bool) { unsafe { raw::dota_cm_CDOTA_Buff_SetDuration(self.0, flDuration, if bInformClient { 1 } else { 0 }) } }
    /// VScript: `CDOTA_Buff:SetOverheadEffectOffset` (`both`)
    pub fn set_overhead_effect_offset(self, flOffset: f32) -> bool { unsafe { raw::dota_cm_CDOTA_Buff_SetOverheadEffectOffset(self.0, flOffset) != 0 } }
    /// VScript: `CDOTA_Buff:SetStackCount` (`both`)
    pub fn set_stack_count(self, iCount: i32) { unsafe { raw::dota_cm_CDOTA_Buff_SetStackCount(self.0, iCount) } }
    /// Start this modifier's think function (OnIntervalThink) with the given interval (float).  To stop, call with -1.
    ///
    /// VScript: `CDOTA_Buff:StartIntervalThink` (`both`)
    pub fn start_interval_think(self, flInterval: f32) { unsafe { raw::dota_cm_CDOTA_Buff_StartIntervalThink(self.0, flInterval) } }
    /// True/false if this modifier is active on illusions.
    ///
    /// VScript: `CDOTA_Modifier_Lua:AllowIllusionDuplicate` (`both`)
    pub fn allow_illusion_duplicate(self) -> bool { unsafe { raw::dota_cm_CDOTA_Modifier_Lua_AllowIllusionDuplicate(self.0) != 0 } }
    /// VScript: `CDOTA_Modifier_Lua:CanParentBeAutoAttacked` (`both`)
    pub fn can_parent_be_auto_attacked(self) -> bool { unsafe { raw::dota_cm_CDOTA_Modifier_Lua_CanParentBeAutoAttacked(self.0) != 0 } }
    /// Return the types of attributes applied to this modifier.
    ///
    /// VScript: `CDOTA_Modifier_Lua:GetAttributes` (`both`)
    pub fn get_attributes(self) -> i32 { unsafe { raw::dota_cm_CDOTA_Modifier_Lua_GetAttributes(self.0) } }
    /// Return true/false if this entity should receive the aura under specific conditions.
    ///
    /// VScript: `CDOTA_Modifier_Lua:GetAuraEntityReject` (`both`)
    pub fn get_aura_entity_reject(self, hEntity: Entity) -> bool { unsafe { raw::dota_cm_CDOTA_Modifier_Lua_GetAuraEntityReject(self.0, hEntity.0) != 0 } }
    /// Return the range around the parent this aura tries to apply its buff.
    ///
    /// VScript: `CDOTA_Modifier_Lua:GetAuraRadius` (`both`)
    pub fn get_aura_radius(self) -> f32 { unsafe { raw::dota_cm_CDOTA_Modifier_Lua_GetAuraRadius(self.0) } }
    /// Return the unit flags this aura respects when placing buffs.
    ///
    /// VScript: `CDOTA_Modifier_Lua:GetAuraSearchFlags` (`both`)
    pub fn get_aura_search_flags(self) -> i32 { unsafe { raw::dota_cm_CDOTA_Modifier_Lua_GetAuraSearchFlags(self.0) } }
    /// Return the teams this aura applies its buff to.
    ///
    /// VScript: `CDOTA_Modifier_Lua:GetAuraSearchTeam` (`both`)
    pub fn get_aura_search_team(self) -> i32 { unsafe { raw::dota_cm_CDOTA_Modifier_Lua_GetAuraSearchTeam(self.0) } }
    /// Return the unit classifications this aura applies its buff to.
    ///
    /// VScript: `CDOTA_Modifier_Lua:GetAuraSearchType` (`both`)
    pub fn get_aura_search_type(self) -> i32 { unsafe { raw::dota_cm_CDOTA_Modifier_Lua_GetAuraSearchType(self.0) } }
    /// A Modifier that listens to MODIFIER_PROPERTY_PREATTACK_CRITICALSTRIKE has to have a GetCritDamage implementation so we can know when to evaluate it. Value should be in 'times the original value format' e.g: 1.5 not 150.
    ///
    /// VScript: `CDOTA_Modifier_Lua:GetCritDamage` (`both`)
    pub fn get_crit_damage(self) -> f32 { unsafe { raw::dota_cm_CDOTA_Modifier_Lua_GetCritDamage(self.0) } }
    /// Return the attach type of the particle system from GetEffectName.
    ///
    /// VScript: `CDOTA_Modifier_Lua:GetEffectAttachType` (`both`)
    pub fn get_effect_attach_type(self) -> i32 { unsafe { raw::dota_cm_CDOTA_Modifier_Lua_GetEffectAttachType(self.0) } }
    /// Return the priority order this modifier will be applied over others.
    ///
    /// VScript: `CDOTA_Modifier_Lua:GetPriority` (`both`)
    pub fn get_priority(self) -> i32 { unsafe { raw::dota_cm_CDOTA_Modifier_Lua_GetPriority(self.0) } }
    /// Relationship of this hero effect with those from other buffs (higher is more likely to be shown).
    ///
    /// VScript: `CDOTA_Modifier_Lua:HeroEffectPriority` (`both`)
    pub fn hero_effect_priority(self) -> i32 { unsafe { raw::dota_cm_CDOTA_Modifier_Lua_HeroEffectPriority(self.0) } }
    /// True/false if this modifier is an aura.
    ///
    /// VScript: `CDOTA_Modifier_Lua:IsAura` (`both`)
    pub fn is_aura(self) -> bool { unsafe { raw::dota_cm_CDOTA_Modifier_Lua_IsAura(self.0) != 0 } }
    /// True/false if this aura provides buffs when the parent is dead.
    ///
    /// VScript: `CDOTA_Modifier_Lua:IsAuraActiveOnDeath` (`both`)
    pub fn is_aura_active_on_death(self) -> bool { unsafe { raw::dota_cm_CDOTA_Modifier_Lua_IsAuraActiveOnDeath(self.0) != 0 } }
    /// True/false if this modifier should be displayed on the buff bar.
    ///
    /// VScript: `CDOTA_Modifier_Lua:IsHidden` (`both`)
    pub fn is_hidden(self) -> bool { unsafe { raw::dota_cm_CDOTA_Modifier_Lua_IsHidden(self.0) != 0 } }
    /// VScript: `CDOTA_Modifier_Lua:IsPermanent` (`both`)
    pub fn is_permanent(self) -> bool { unsafe { raw::dota_cm_CDOTA_Modifier_Lua_IsPermanent(self.0) != 0 } }
    /// True/false if this modifier can be purged.
    ///
    /// VScript: `CDOTA_Modifier_Lua:IsPurgable` (`both`)
    pub fn is_purgable(self) -> bool { unsafe { raw::dota_cm_CDOTA_Modifier_Lua_IsPurgable(self.0) != 0 } }
    /// True/false if this modifier can be purged by strong dispels.
    ///
    /// VScript: `CDOTA_Modifier_Lua:IsPurgeException` (`both`)
    pub fn is_purge_exception(self) -> bool { unsafe { raw::dota_cm_CDOTA_Modifier_Lua_IsPurgeException(self.0) != 0 } }
    /// Runs when the modifier is created.
    ///
    /// VScript: `CDOTA_Modifier_Lua:OnCreated` (`both`)
    pub fn on_created(self, table: Entity) { unsafe { raw::dota_cm_CDOTA_Modifier_Lua_OnCreated(self.0, table.0) } }
    /// Runs when the modifier is destroyed (after unit loses modifier).
    ///
    /// VScript: `CDOTA_Modifier_Lua:OnDestroy` (`both`)
    pub fn on_destroy(self) { unsafe { raw::dota_cm_CDOTA_Modifier_Lua_OnDestroy(self.0) } }
    /// Runs when the think interval occurs.
    ///
    /// VScript: `CDOTA_Modifier_Lua:OnIntervalThink` (`both`)
    pub fn on_interval_think(self) { unsafe { raw::dota_cm_CDOTA_Modifier_Lua_OnIntervalThink(self.0) } }
    /// Runs when the modifier is refreshed.
    ///
    /// VScript: `CDOTA_Modifier_Lua:OnRefresh` (`both`)
    pub fn on_refresh(self, table: Entity) { unsafe { raw::dota_cm_CDOTA_Modifier_Lua_OnRefresh(self.0, table.0) } }
    /// Runs when the modifier is destroyed (before unit loses modifier).
    ///
    /// VScript: `CDOTA_Modifier_Lua:OnRemoved` (`both`)
    pub fn on_removed(self, bDeath: bool) { unsafe { raw::dota_cm_CDOTA_Modifier_Lua_OnRemoved(self.0, if bDeath { 1 } else { 0 }) } }
    /// Runs when stack count changes (param is old count).
    ///
    /// VScript: `CDOTA_Modifier_Lua:OnStackCountChanged` (`both`)
    pub fn on_stack_count_changed(self, iStackCount: i32) { unsafe { raw::dota_cm_CDOTA_Modifier_Lua_OnStackCountChanged(self.0, iStackCount) } }
    /// Returns true or false on if the effects of this modifier should pierce debuff immunity. By default uses the setting from the ability.
    ///
    /// VScript: `CDOTA_Modifier_Lua:PiercesDebuffImmunity` (`both`)
    pub fn pierces_debuff_immunity(self) -> bool { unsafe { raw::dota_cm_CDOTA_Modifier_Lua_PiercesDebuffImmunity(self.0) != 0 } }
    /// True/false if this modifier is removed when the parent dies.
    ///
    /// VScript: `CDOTA_Modifier_Lua:RemoveOnDeath` (`both`)
    pub fn remove_on_death(self) -> bool { unsafe { raw::dota_cm_CDOTA_Modifier_Lua_RemoveOnDeath(self.0) != 0 } }
    /// VScript: `CDOTA_Modifier_Lua:SetHasCustomTransmitterData` (`both`)
    pub fn set_has_custom_transmitter_data(self, bHasCustomData: bool) { unsafe { raw::dota_cm_CDOTA_Modifier_Lua_SetHasCustomTransmitterData(self.0, if bHasCustomData { 1 } else { 0 }) } }
    /// Apply the overhead offset to the attached effect.
    ///
    /// VScript: `CDOTA_Modifier_Lua:ShouldUseOverheadOffset` (`both`)
    pub fn should_use_overhead_offset(self) -> bool { unsafe { raw::dota_cm_CDOTA_Modifier_Lua_ShouldUseOverheadOffset(self.0) != 0 } }
    /// Relationship of this status effect with those from other buffs (higher is more likely to be shown).
    ///
    /// VScript: `CDOTA_Modifier_Lua:StatusEffectPriority` (`both`)
    pub fn status_effect_priority(self) -> i32 { unsafe { raw::dota_cm_CDOTA_Modifier_Lua_StatusEffectPriority(self.0) } }
    /// Draws a world-space axis-aligned box. Specify bounds in world space.
    ///
    /// VScript: `CDebugOverlayScriptHelper:Box` (`both`)
    pub fn _box(self, arg1: Vec3, arg2: Vec3, arg3: i32, arg4: i32, arg5: i32, arg6: i32, arg7: bool, arg8: f32) { unsafe { raw::dota_cm_CDebugOverlayScriptHelper_Box(self.0, arg1.x, arg1.y, arg1.z, arg2.x, arg2.y, arg2.z, arg3, arg4, arg5, arg6, if arg7 { 1 } else { 0 }, arg8) } }
    /// Draws a circle oriented to the screen. Specify center in world space.
    ///
    /// VScript: `CDebugOverlayScriptHelper:CircleScreenOriented` (`both`)
    pub fn circle_screen_oriented(self, arg1: Vec3, arg2: f32, arg3: i32, arg4: i32, arg5: i32, arg6: i32, arg7: bool, arg8: f32) { unsafe { raw::dota_cm_CDebugOverlayScriptHelper_CircleScreenOriented(self.0, arg1.x, arg1.y, arg1.z, arg2, arg3, arg4, arg5, arg6, if arg7 { 1 } else { 0 }, arg8) } }
    /// Draws a wireframe cone. Specify endpoint and direction in world space.
    ///
    /// VScript: `CDebugOverlayScriptHelper:Cone` (`both`)
    pub fn cone(self, arg1: Vec3, arg2: Vec3, arg3: f32, arg4: f32, arg5: i32, arg6: i32, arg7: i32, arg8: i32, arg9: bool, arg10: f32) { unsafe { raw::dota_cm_CDebugOverlayScriptHelper_Cone(self.0, arg1.x, arg1.y, arg1.z, arg2.x, arg2.y, arg2.z, arg3, arg4, arg5, arg6, arg7, arg8, if arg9 { 1 } else { 0 }, arg10) } }
    /// Draws a screen-aligned cross. Specify origin in world space.
    ///
    /// VScript: `CDebugOverlayScriptHelper:Cross` (`both`)
    pub fn cross(self, arg1: Vec3, arg2: f32, arg3: i32, arg4: i32, arg5: i32, arg6: i32, arg7: bool, arg8: f32) { unsafe { raw::dota_cm_CDebugOverlayScriptHelper_Cross(self.0, arg1.x, arg1.y, arg1.z, arg2, arg3, arg4, arg5, arg6, if arg7 { 1 } else { 0 }, arg8) } }
    /// Draws a world-aligned cross. Specify origin in world space.
    ///
    /// VScript: `CDebugOverlayScriptHelper:Cross3D` (`both`)
    pub fn cross3_d(self, arg1: Vec3, arg2: f32, arg3: i32, arg4: i32, arg5: i32, arg6: i32, arg7: bool, arg8: f32) { unsafe { raw::dota_cm_CDebugOverlayScriptHelper_Cross3D(self.0, arg1.x, arg1.y, arg1.z, arg2, arg3, arg4, arg5, arg6, if arg7 { 1 } else { 0 }, arg8) } }
    /// Draws a dashed line. Specify endpoints in world space.
    ///
    /// VScript: `CDebugOverlayScriptHelper:DrawTickMarkedLine` (`both`)
    pub fn draw_tick_marked_line(self, arg1: Vec3, arg2: Vec3, arg3: f32, arg4: i32, arg5: i32, arg6: i32, arg7: i32, arg8: i32, arg9: bool, arg10: f32) { unsafe { raw::dota_cm_CDebugOverlayScriptHelper_DrawTickMarkedLine(self.0, arg1.x, arg1.y, arg1.z, arg2.x, arg2.y, arg2.z, arg3, arg4, arg5, arg6, arg7, arg8, if arg9 { 1 } else { 0 }, arg10) } }
    /// Draws the attachments of the entity.
    ///
    /// VScript: `CDebugOverlayScriptHelper:EntityAttachments` (`both`)
    pub fn entity_attachments(self, arg1: Entity, arg2: f32, arg3: f32) { unsafe { raw::dota_cm_CDebugOverlayScriptHelper_EntityAttachments(self.0, arg1.0, arg2, arg3) } }
    /// Draws the axis of the entity origin.
    ///
    /// VScript: `CDebugOverlayScriptHelper:EntityAxis` (`both`)
    pub fn entity_axis(self, arg1: Entity, arg2: f32, arg3: bool, arg4: f32) { unsafe { raw::dota_cm_CDebugOverlayScriptHelper_EntityAxis(self.0, arg1.0, arg2, if arg3 { 1 } else { 0 }, arg4) } }
    /// Draws bounds of an entity.
    ///
    /// VScript: `CDebugOverlayScriptHelper:EntityBounds` (`both`)
    pub fn entity_bounds(self, arg1: Entity, arg2: i32, arg3: i32, arg4: i32, arg5: i32, arg6: bool, arg7: f32) { unsafe { raw::dota_cm_CDebugOverlayScriptHelper_EntityBounds(self.0, arg1.0, arg2, arg3, arg4, arg5, if arg6 { 1 } else { 0 }, arg7) } }
    /// Draws the skeleton of the entity.
    ///
    /// VScript: `CDebugOverlayScriptHelper:EntitySkeleton` (`both`)
    pub fn entity_skeleton(self, arg1: Entity, arg2: f32) { unsafe { raw::dota_cm_CDebugOverlayScriptHelper_EntitySkeleton(self.0, arg1.0, arg2) } }
    /// Draws text on an entity.
    ///
    /// VScript: `CDebugOverlayScriptHelper:EntityText` (`both`)
    pub fn entity_text(self, arg1: Entity, arg2: i32, arg3: &str, arg4: i32, arg5: i32, arg6: i32, arg7: i32, arg8: f32) { unsafe { raw::dota_cm_CDebugOverlayScriptHelper_EntityText(self.0, arg1.0, arg2, arg3.as_ptr(), arg3.len(), arg4, arg5, arg6, arg7, arg8) } }
    /// Draws a horizontal arrow. Specify endpoints in world space.
    ///
    /// VScript: `CDebugOverlayScriptHelper:HorzArrow` (`both`)
    pub fn horz_arrow(self, arg1: Vec3, arg2: Vec3, arg3: f32, arg4: i32, arg5: i32, arg6: i32, arg7: i32, arg8: bool, arg9: f32) { unsafe { raw::dota_cm_CDebugOverlayScriptHelper_HorzArrow(self.0, arg1.x, arg1.y, arg1.z, arg2.x, arg2.y, arg2.z, arg3, arg4, arg5, arg6, arg7, if arg8 { 1 } else { 0 }, arg9) } }
    /// Draws a line between two points.
    ///
    /// VScript: `CDebugOverlayScriptHelper:Line` (`both`)
    pub fn line(self, arg1: Vec3, arg2: Vec3, arg3: i32, arg4: i32, arg5: i32, arg6: i32, arg7: bool, arg8: f32) { unsafe { raw::dota_cm_CDebugOverlayScriptHelper_Line(self.0, arg1.x, arg1.y, arg1.z, arg2.x, arg2.y, arg2.z, arg3, arg4, arg5, arg6, if arg7 { 1 } else { 0 }, arg8) } }
    /// Pops the identifier used to group overlays. Overlays marked with this identifier can be deleted in a big batch.
    ///
    /// VScript: `CDebugOverlayScriptHelper:PopDebugOverlayScope` (`both`)
    pub fn pop_debug_overlay_scope(self) { unsafe { raw::dota_cm_CDebugOverlayScriptHelper_PopDebugOverlayScope(self.0) } }
    /// Draws a solid cone. Specify endpoint and direction in world space.
    ///
    /// VScript: `CDebugOverlayScriptHelper:SolidCone` (`both`)
    pub fn solid_cone(self, arg1: Vec3, arg2: Vec3, arg3: f32, arg4: f32, arg5: i32, arg6: i32, arg7: i32, arg8: i32, arg9: bool, arg10: f32) { unsafe { raw::dota_cm_CDebugOverlayScriptHelper_SolidCone(self.0, arg1.x, arg1.y, arg1.z, arg2.x, arg2.y, arg2.z, arg3, arg4, arg5, arg6, arg7, arg8, if arg9 { 1 } else { 0 }, arg10) } }
    /// Draws a wireframe sphere. Specify center in world space.
    ///
    /// VScript: `CDebugOverlayScriptHelper:Sphere` (`both`)
    pub fn sphere(self, arg1: Vec3, arg2: f32, arg3: i32, arg4: i32, arg5: i32, arg6: i32, arg7: bool, arg8: f32) { unsafe { raw::dota_cm_CDebugOverlayScriptHelper_Sphere(self.0, arg1.x, arg1.y, arg1.z, arg2, arg3, arg4, arg5, arg6, if arg7 { 1 } else { 0 }, arg8) } }
    /// Draws 2D text. Specify origin in world space.
    ///
    /// VScript: `CDebugOverlayScriptHelper:Text` (`both`)
    pub fn text(self, arg1: Vec3, arg2: i32, arg3: &str, arg4: f32, arg5: i32, arg6: i32, arg7: i32, arg8: i32, arg9: f32) { unsafe { raw::dota_cm_CDebugOverlayScriptHelper_Text(self.0, arg1.x, arg1.y, arg1.z, arg2, arg3.as_ptr(), arg3.len(), arg4, arg5, arg6, arg7, arg8, arg9) } }
    /// Draws a filled triangle. Specify vertices in world space.
    ///
    /// VScript: `CDebugOverlayScriptHelper:Triangle` (`both`)
    pub fn triangle(self, arg1: Vec3, arg2: Vec3, arg3: Vec3, arg4: i32, arg5: i32, arg6: i32, arg7: i32, arg8: bool, arg9: f32) { unsafe { raw::dota_cm_CDebugOverlayScriptHelper_Triangle(self.0, arg1.x, arg1.y, arg1.z, arg2.x, arg2.y, arg2.z, arg3.x, arg3.y, arg3.z, arg4, arg5, arg6, arg7, if arg8 { 1 } else { 0 }, arg9) } }
    /// Draws a vertical arrow. Specify endpoints in world space.
    ///
    /// VScript: `CDebugOverlayScriptHelper:VertArrow` (`both`)
    pub fn vert_arrow(self, arg1: Vec3, arg2: Vec3, arg3: f32, arg4: i32, arg5: i32, arg6: i32, arg7: i32, arg8: bool, arg9: f32) { unsafe { raw::dota_cm_CDebugOverlayScriptHelper_VertArrow(self.0, arg1.x, arg1.y, arg1.z, arg2.x, arg2.y, arg2.z, arg3, arg4, arg5, arg6, arg7, if arg8 { 1 } else { 0 }, arg9) } }
    /// Draws a arrow associated with a specific yaw. Specify endpoints in world space.
    ///
    /// VScript: `CDebugOverlayScriptHelper:YawArrow` (`both`)
    pub fn yaw_arrow(self, arg1: Vec3, arg2: f32, arg3: f32, arg4: f32, arg5: i32, arg6: i32, arg7: i32, arg8: i32, arg9: bool, arg10: f32) { unsafe { raw::dota_cm_CDebugOverlayScriptHelper_YawArrow(self.0, arg1.x, arg1.y, arg1.z, arg2, arg3, arg4, arg5, arg6, arg7, arg8, if arg9 { 1 } else { 0 }, arg10) } }
    /// Begin an iteration over the list of entities.
    ///
    /// VScript: `CEntities:First` (`both`)
    pub fn first(self) -> Entity { Entity(unsafe { raw::dota_cm_CEntities_First(self.0) }) }
    /// Get the local player controller (backcompat).
    ///
    /// VScript: `CEntities:GetLocalPlayer` (`both`)
    pub fn get_local_player(self) -> Entity { Entity(unsafe { raw::dota_cm_CEntities_GetLocalPlayer(self.0) }) }
    /// Get the local player controller.
    ///
    /// VScript: `CEntities:GetLocalPlayerController` (`both`)
    pub fn get_local_player_controller(self) -> Entity { Entity(unsafe { raw::dota_cm_CEntities_GetLocalPlayerController(self.0) }) }
    /// Get the local player pawn.
    ///
    /// VScript: `CEntities:GetLocalPlayerPawn` (`both`)
    pub fn get_local_player_pawn(self) -> Entity { Entity(unsafe { raw::dota_cm_CEntities_GetLocalPlayerPawn(self.0) }) }
    /// Continue an iteration over the list of entities, providing reference to a previously found entity.
    ///
    /// VScript: `CEntities:Next` (`both`)
    pub fn next(self, arg1: Entity) -> Entity { Entity(unsafe { raw::dota_cm_CEntities_Next(self.0, arg1.0) }) }
    /// Adds an I/O connection that will call the named function on this entity when the specified output fires.
    ///
    /// VScript: `CEntityInstance:ConnectOutput` (`both`)
    pub fn connect_output(self, arg1: &str, arg2: &str) { unsafe { raw::dota_cm_CEntityInstance_ConnectOutput(self.0, arg1.as_ptr(), arg1.len(), arg2.as_ptr(), arg2.len()) } }
    /// Removes a connected script function from an I/O event on this entity.
    ///
    /// VScript: `CEntityInstance:DisconnectOutput` (`both`)
    pub fn disconnect_output(self, arg1: &str, arg2: &str) { unsafe { raw::dota_cm_CEntityInstance_DisconnectOutput(self.0, arg1.as_ptr(), arg1.len(), arg2.as_ptr(), arg2.len()) } }
    /// Removes a connected script function from an I/O event on the passed entity.
    ///
    /// VScript: `CEntityInstance:DisconnectRedirectedOutput` (`both`)
    pub fn disconnect_redirected_output(self, arg1: &str, arg2: &str, arg3: Entity) { unsafe { raw::dota_cm_CEntityInstance_DisconnectRedirectedOutput(self.0, arg1.as_ptr(), arg1.len(), arg2.as_ptr(), arg2.len(), arg3.0) } }
    /// Get the entity as an EHANDLE.
    ///
    /// VScript: `CEntityInstance:GetEntityHandle` (`both`)
    pub fn get_entity_handle(self) -> Entity { Entity(unsafe { raw::dota_cm_CEntityInstance_GetEntityHandle(self.0) }) }
    /// VScript: `CEntityInstance:GetEntityIndex` (`both`)
    pub fn get_entity_index(self) -> i32 { unsafe { raw::dota_cm_CEntityInstance_GetEntityIndex(self.0) } }
    /// Get Integer Attribute.
    ///
    /// VScript: `CEntityInstance:GetIntAttr` (`both`)
    pub fn get_int_attr(self, arg1: &str) -> i32 { unsafe { raw::dota_cm_CEntityInstance_GetIntAttr(self.0, arg1.as_ptr(), arg1.len()) } }
    /// Retrieve, creating if necessary, the private per-instance script-side data associated with an entity.
    ///
    /// VScript: `CEntityInstance:GetOrCreatePrivateScriptScope` (`both`)
    pub fn get_or_create_private_script_scope(self) -> Entity { Entity(unsafe { raw::dota_cm_CEntityInstance_GetOrCreatePrivateScriptScope(self.0) }) }
    /// Retrieve, creating if necessary, the public script-side data associated with an entity.
    ///
    /// VScript: `CEntityInstance:GetOrCreatePublicScriptScope` (`both`)
    pub fn get_or_create_public_script_scope(self) -> Entity { Entity(unsafe { raw::dota_cm_CEntityInstance_GetOrCreatePublicScriptScope(self.0) }) }
    /// Retrieve the private per-instance script-side data associated with an entity.
    ///
    /// VScript: `CEntityInstance:GetPrivateScriptScope` (`both`)
    pub fn get_private_script_scope(self) -> Entity { Entity(unsafe { raw::dota_cm_CEntityInstance_GetPrivateScriptScope(self.0) }) }
    /// Retrieve the public script-side data associated with an entity.
    ///
    /// VScript: `CEntityInstance:GetPublicScriptScope` (`both`)
    pub fn get_public_script_scope(self) -> Entity { Entity(unsafe { raw::dota_cm_CEntityInstance_GetPublicScriptScope(self.0) }) }
    /// Adds an I/O connection that will call the named function on the passed entity when the specified output fires.
    ///
    /// VScript: `CEntityInstance:RedirectOutput` (`both`)
    pub fn redirect_output(self, arg1: &str, arg2: &str, arg3: Entity) { unsafe { raw::dota_cm_CEntityInstance_RedirectOutput(self.0, arg1.as_ptr(), arg1.len(), arg2.as_ptr(), arg2.len(), arg3.0) } }
    /// Delete this entity.
    ///
    /// VScript: `CEntityInstance:RemoveSelf` (`both`)
    pub fn remove_self(self) { unsafe { raw::dota_cm_CEntityInstance_RemoveSelf(self.0) } }
    /// Set Integer Attribute.
    ///
    /// VScript: `CEntityInstance:SetIntAttr` (`both`)
    pub fn set_int_attr(self, arg1: &str, arg2: i32) { unsafe { raw::dota_cm_CEntityInstance_SetIntAttr(self.0, arg1.as_ptr(), arg1.len(), arg2) } }
    /// Hides this layer.
    ///
    /// VScript: `CInfoWorldLayer:HideWorldLayer` (`both`)
    pub fn hide_world_layer(self) { unsafe { raw::dota_cm_CInfoWorldLayer_HideWorldLayer(self.0) } }
    /// Shows this layer.
    ///
    /// VScript: `CInfoWorldLayer:ShowWorldLayer` (`both`)
    pub fn show_world_layer(self) { unsafe { raw::dota_cm_CInfoWorldLayer_ShowWorldLayer(self.0) } }
    /// Triggers the logic_relay.
    ///
    /// VScript: `CLogicRelay:Trigger` (`both`)
    pub fn trigger(self, hActivator: Entity, hCaller: Entity) { unsafe { raw::dota_cm_CLogicRelay_Trigger(self.0, hActivator.0, hCaller.0) } }
    /// Add an output.
    ///
    /// VScript: `CNativeOutputs:AddOutput` (`both`)
    pub fn add_output(self, arg1: &str, arg2: &str) { unsafe { raw::dota_cm_CNativeOutputs_AddOutput(self.0, arg1.as_ptr(), arg1.len(), arg2.as_ptr(), arg2.len()) } }
    /// Initialize with number of outputs.
    ///
    /// VScript: `CNativeOutputs:Init` (`both`)
    pub fn init(self, arg1: i32) { unsafe { raw::dota_cm_CNativeOutputs_Init(self.0, arg1) } }
    /// Deletes any spawn groups that this point_template has spawned. Note: The point_template will not be deleted by this.
    ///
    /// VScript: `CPointTemplate:DeleteCreatedSpawnGroups` (`both`)
    pub fn delete_created_spawn_groups(self) { unsafe { raw::dota_cm_CPointTemplate_DeleteCreatedSpawnGroups(self.0) } }
    /// Spawns all of the entities the point_template is pointing at.
    ///
    /// VScript: `CPointTemplate:ForceSpawn` (`both`)
    pub fn force_spawn(self) { unsafe { raw::dota_cm_CPointTemplate_ForceSpawn(self.0) } }
    /// Get the list of the most recent spawned entities.
    ///
    /// VScript: `CPointTemplate:GetSpawnedEntities` (`both`)
    pub fn get_spawned_entities(self) -> Entity { Entity(unsafe { raw::dota_cm_CPointTemplate_GetSpawnedEntities(self.0) }) }
    /// Set a callback for when the template spawns entities. The spawned entities will be passed in as an array.
    ///
    /// VScript: `CPointTemplate:SetSpawnCallback` (`both`)
    pub fn set_spawn_callback(self, hCallbackFunc: Entity, hCallbackScope: Entity) { unsafe { raw::dota_cm_CPointTemplate_SetSpawnCallback(self.0, hCallbackFunc.0, hCallbackScope.0) } }
    /// Creates a new particle effect.
    ///
    /// VScript: `CScriptParticleManager:CreateParticle` (`both`)
    pub fn create_particle(self, arg1: &str, arg2: i32, arg3: Entity) -> i32 { unsafe { raw::dota_cm_CScriptParticleManager_CreateParticle(self.0, arg1.as_ptr(), arg1.len(), arg2, arg3.0) } }
    /// Creates a new particle effect that only plays for the specified player.
    ///
    /// VScript: `CScriptParticleManager:CreateParticleForPlayer` (`both`)
    pub fn create_particle_for_player(self, arg1: &str, arg2: i32, arg3: Entity, arg4: Entity) -> i32 { unsafe { raw::dota_cm_CScriptParticleManager_CreateParticleForPlayer(self.0, arg1.as_ptr(), arg1.len(), arg2, arg3.0, arg4.0) } }
    /// Creates a new particle effect that only plays for the specified team.
    ///
    /// VScript: `CScriptParticleManager:CreateParticleForTeam` (`both`)
    pub fn create_particle_for_team(self, arg1: &str, arg2: i32, arg3: Entity, arg4: i32) -> i32 { unsafe { raw::dota_cm_CScriptParticleManager_CreateParticleForTeam(self.0, arg1.as_ptr(), arg1.len(), arg2, arg3.0, arg4) } }
    /// Destroy a particle, if bDestroyImmediately destroy it without playing end caps.
    ///
    /// VScript: `CScriptParticleManager:DestroyParticle` (`both`)
    pub fn destroy_particle(self, arg1: i32, arg2: bool) { unsafe { raw::dota_cm_CScriptParticleManager_DestroyParticle(self.0, arg1, if arg2 { 1 } else { 0 }) } }
    /// Frees the specified particle index.
    ///
    /// VScript: `CScriptParticleManager:ReleaseParticleIndex` (`both`)
    pub fn release_particle_index(self, arg1: i32) { unsafe { raw::dota_cm_CScriptParticleManager_ReleaseParticleIndex(self.0, arg1) } }
    /// VScript: `CScriptParticleManager:SetParticleAlwaysSimulate` (`both`)
    pub fn set_particle_always_simulate(self, arg1: i32) { unsafe { raw::dota_cm_CScriptParticleManager_SetParticleAlwaysSimulate(self.0, arg1) } }
    /// Set the control point data for a control on a particle effect.
    ///
    /// VScript: `CScriptParticleManager:SetParticleControl` (`both`)
    pub fn set_particle_control(self, arg1: i32, arg2: i32, arg3: Vec3) { unsafe { raw::dota_cm_CScriptParticleManager_SetParticleControl(self.0, arg1, arg2, arg3.x, arg3.y, arg3.z) } }
    /// [OBSOLETE - Use SetParticleControlTransformForward] (int nFXIndex, int nPoint, vForward).
    ///
    /// VScript: `CScriptParticleManager:SetParticleControlForward` (`both`)
    pub fn set_particle_control_forward(self, int_nFXIndex: i32, int_nPoint: i32, vForward: Vec3) { unsafe { raw::dota_cm_CScriptParticleManager_SetParticleControlForward(self.0, int_nFXIndex, int_nPoint, vForward.x, vForward.y, vForward.z) } }
    /// [OBSOLETE - Use SetParticleControlTransform] (int nFXIndex, int nPoint, vForward, vRight, vUp) - Set the orientation for a control on a particle effect (NOTE: This is left handed -- bad!!).
    ///
    /// VScript: `CScriptParticleManager:SetParticleControlOrientation` (`both`)
    pub fn set_particle_control_orientation(self, arg1: i32, arg2: i32, arg3: Vec3, arg4: Vec3, arg5: Vec3) { unsafe { raw::dota_cm_CScriptParticleManager_SetParticleControlOrientation(self.0, arg1, arg2, arg3.x, arg3.y, arg3.z, arg4.x, arg4.y, arg4.z, arg5.x, arg5.y, arg5.z) } }
    /// [OBSOLETE - Use SetParticleControlTransform] (int nFXIndex, int nPoint, Vector vecForward, Vector vecLeft, Vector vecUp) - Set the orientation for a control on a particle effect.
    ///
    /// VScript: `CScriptParticleManager:SetParticleControlOrientationFLU` (`both`)
    pub fn set_particle_control_orientation_flu(self, arg1: i32, arg2: i32, arg3: Vec3, arg4: Vec3, arg5: Vec3) { unsafe { raw::dota_cm_CScriptParticleManager_SetParticleControlOrientationFLU(self.0, arg1, arg2, arg3.x, arg3.y, arg3.z, arg4.x, arg4.y, arg4.z, arg5.x, arg5.y, arg5.z) } }
    /// VScript: `CScriptParticleManager:SetParticleControlTransform` (`both`)
    pub fn set_particle_control_transform(self, int_nFXIndex: i32, int_nPoint: i32, vOrigin: Vec3, qAngles: Vec3) { unsafe { raw::dota_cm_CScriptParticleManager_SetParticleControlTransform(self.0, int_nFXIndex, int_nPoint, vOrigin.x, vOrigin.y, vOrigin.z, qAngles.x, qAngles.y, qAngles.z) } }
    /// VScript: `CScriptParticleManager:SetParticleControlTransformForward` (`both`)
    pub fn set_particle_control_transform_forward(self, int_nFXIndex: i32, int_nPoint: i32, vOrigin: Vec3, vForward: Vec3) { unsafe { raw::dota_cm_CScriptParticleManager_SetParticleControlTransformForward(self.0, int_nFXIndex, int_nPoint, vOrigin.x, vOrigin.y, vOrigin.z, vForward.x, vForward.y, vForward.z) } }
    /// VScript: `CScriptParticleManager:SetParticleFoWProperties` (`both`)
    pub fn set_particle_fo_w_properties(self, arg1: i32, arg2: i32, arg3: i32, arg4: f32) { unsafe { raw::dota_cm_CScriptParticleManager_SetParticleFoWProperties(self.0, arg1, arg2, arg3, arg4) } }
    /// VScript: `CScriptParticleManager:SetParticleShouldCheckFoW` (`both`)
    pub fn set_particle_should_check_fo_w(self, arg1: i32, arg2: bool) -> bool { unsafe { raw::dota_cm_CScriptParticleManager_SetParticleShouldCheckFoW(self.0, arg1, if arg2 { 1 } else { 0 }) != 0 } }
    /// Precaches a specific resource.
    ///
    /// VScript: `CScriptPrecacheContext:AddResource` (`both`)
    pub fn add_resource(self, arg1: &str) { unsafe { raw::dota_cm_CScriptPrecacheContext_AddResource(self.0, arg1.as_ptr(), arg1.len()) } }
    /// Get the health of this entity.
    ///
    /// VScript: `C_BaseEntity:GetHealth` (`both`)
    pub fn get_health(self) -> i32 { unsafe { raw::dota_cm_C_BaseEntity_GetHealth(self.0) } }
    /// Get the maximum health of this entity.
    ///
    /// VScript: `C_BaseEntity:GetMaxHealth` (`both`)
    pub fn get_max_health(self) -> i32 { unsafe { raw::dota_cm_C_BaseEntity_GetMaxHealth(self.0) } }
    /// Get the team number of this entity.
    ///
    /// VScript: `C_BaseEntity:GetTeamNumber` (`both`)
    pub fn get_team_number(self) -> i32 { unsafe { raw::dota_cm_C_BaseEntity_GetTeamNumber(self.0) } }
    /// Set a think function on this entity.
    ///
    /// VScript: `C_BaseEntity:SetContextThink` (`both`)
    pub fn set_context_think(self, pszContextName: &str, hThinkFunc: Entity, flInterval: f32) { unsafe { raw::dota_cm_C_BaseEntity_SetContextThink(self.0, pszContextName.as_ptr(), pszContextName.len(), hThinkFunc.0, flInterval) } }
    /// Get the alpha modulation of this entity.
    ///
    /// VScript: `C_BaseModelEntity:GetRenderAlpha` (`both`)
    pub fn get_render_alpha(self) -> i32 { unsafe { raw::dota_cm_C_BaseModelEntity_GetRenderAlpha(self.0) } }
    /// VScript: `C_DOTABaseAbility:GetBehavior` (`both`)
    pub fn get_behavior(self) -> f32 { unsafe { raw::dota_cm_C_DOTABaseAbility_GetBehavior(self.0) } }
    /// Get ability behavior flags as an int for compatability.
    ///
    /// VScript: `C_DOTABaseAbility:GetBehaviorInt` (`both`)
    pub fn get_behavior_int(self) -> i32 { unsafe { raw::dota_cm_C_DOTABaseAbility_GetBehaviorInt(self.0) } }
    /// VScript: `C_DOTABaseAbility:GetCastPointModifier` (`both`)
    pub fn get_cast_point_modifier(self) -> f32 { unsafe { raw::dota_cm_C_DOTABaseAbility_GetCastPointModifier(self.0) } }
    /// The number of charges remaining on this ability.
    ///
    /// VScript: `C_DOTABaseAbility:GetCurrentAbilityCharges` (`both`)
    pub fn get_current_ability_charges(self) -> i32 { unsafe { raw::dota_cm_C_DOTABaseAbility_GetCurrentAbilityCharges(self.0) } }
    /// Get the current level of the ability.
    ///
    /// VScript: `C_DOTABaseAbility:GetLevel` (`both`)
    pub fn get_level(self) -> i32 { unsafe { raw::dota_cm_C_DOTABaseAbility_GetLevel(self.0) } }
    /// Whether or not this ability is toggled.
    ///
    /// VScript: `C_DOTABaseAbility:GetToggleState` (`both`)
    pub fn get_toggle_state(self) -> bool { unsafe { raw::dota_cm_C_DOTABaseAbility_GetToggleState(self.0) != 0 } }
    /// Whether or not this ability is an item.
    ///
    /// VScript: `C_DOTABaseAbility:IsItem` (`both`)
    pub fn is_item(self) -> bool { unsafe { raw::dota_cm_C_DOTABaseAbility_IsItem(self.0) != 0 } }
    /// VScript: `C_DOTAPlayerController:GetActiveAbility` (`client`)
    pub fn get_active_ability(self) -> Entity { Entity(unsafe { raw::dota_cm_C_DOTAPlayerController_GetActiveAbility(self.0) }) }
    /// VScript: `C_DOTAPlayerController:GetQueryUnit` (`client`)
    pub fn get_query_unit(self) -> Entity { Entity(unsafe { raw::dota_cm_C_DOTAPlayerController_GetQueryUnit(self.0) }) }
    /// VScript: `C_DOTAPlayerController:ShouldDisplayInWorldUIElements` (`client`)
    pub fn should_display_in_world_ui_elements(self) -> bool { unsafe { raw::dota_cm_C_DOTAPlayerController_ShouldDisplayInWorldUIElements(self.0) != 0 } }
    /// Determine whether an issued command with no target is valid.
    ///
    /// VScript: `C_DOTA_Ability_Lua:CastFilterResult` (`both`)
    pub fn cast_filter_result(self) -> i32 { unsafe { raw::dota_cm_C_DOTA_Ability_Lua_CastFilterResult(self.0) } }
    /// Determine whether an issued command on a location is valid.
    ///
    /// VScript: `C_DOTA_Ability_Lua:CastFilterResultLocation` (`both`)
    pub fn cast_filter_result_location(self, vLocation: Vec3) -> i32 { unsafe { raw::dota_cm_C_DOTA_Ability_Lua_CastFilterResultLocation(self.0, vLocation.x, vLocation.y, vLocation.z) } }
    /// Determine whether an issued command on a target is valid.
    ///
    /// VScript: `C_DOTA_Ability_Lua:CastFilterResultTarget` (`both`)
    pub fn cast_filter_result_target(self, hTarget: Entity) -> i32 { unsafe { raw::dota_cm_C_DOTA_Ability_Lua_CastFilterResultTarget(self.0, hTarget.0) } }
    /// Controls the size of the AOE casting cursor.
    ///
    /// VScript: `C_DOTA_Ability_Lua:GetAOERadius` (`both`)
    pub fn get_aoe_radius(self) -> f32 { unsafe { raw::dota_cm_C_DOTA_Ability_Lua_GetAOERadius(self.0) } }
    /// VScript: `C_DOTA_Ability_Lua:GetAbilityChargeRestoreTime` (`both`)
    pub fn get_ability_charge_restore_time(self, iLevel: i32) -> f32 { unsafe { raw::dota_cm_C_DOTA_Ability_Lua_GetAbilityChargeRestoreTime(self.0, iLevel) } }
    /// Return cast point of this ability.
    ///
    /// VScript: `C_DOTA_Ability_Lua:GetCastPoint` (`both`)
    pub fn get_cast_point(self) -> f32 { unsafe { raw::dota_cm_C_DOTA_Ability_Lua_GetCastPoint(self.0) } }
    /// Return cast range of this ability.
    ///
    /// VScript: `C_DOTA_Ability_Lua:GetCastRange` (`both`)
    pub fn get_cast_range(self, vLocation: Vec3, hTarget: Entity) -> i32 { unsafe { raw::dota_cm_C_DOTA_Ability_Lua_GetCastRange(self.0, vLocation.x, vLocation.y, vLocation.z, hTarget.0) } }
    /// VScript: `C_DOTA_Ability_Lua:GetCastRangeBonus` (`both`)
    pub fn get_cast_range_bonus(self, hTarget: Entity, iPseudoCastRange: i32) -> i32 { unsafe { raw::dota_cm_C_DOTA_Ability_Lua_GetCastRangeBonus(self.0, hTarget.0, iPseudoCastRange) } }
    /// Return the channel start time of this ability.
    ///
    /// VScript: `C_DOTA_Ability_Lua:GetChannelStartTime` (`both`)
    pub fn get_channel_start_time(self) -> f32 { unsafe { raw::dota_cm_C_DOTA_Ability_Lua_GetChannelStartTime(self.0) } }
    /// Return the channel time of this ability.
    ///
    /// VScript: `C_DOTA_Ability_Lua:GetChannelTime` (`both`)
    pub fn get_channel_time(self) -> f32 { unsafe { raw::dota_cm_C_DOTA_Ability_Lua_GetChannelTime(self.0) } }
    /// Return health cost per second of channeling at the given level (-1 is current).
    ///
    /// VScript: `C_DOTA_Ability_Lua:GetChannelledHealthCostPerSecond` (`both`)
    pub fn get_channelled_health_cost_per_second(self, iLevel: i32) -> i32 { unsafe { raw::dota_cm_C_DOTA_Ability_Lua_GetChannelledHealthCostPerSecond(self.0, iLevel) } }
    /// Return mana cost at the given level per second while channeling (-1 is current).
    ///
    /// VScript: `C_DOTA_Ability_Lua:GetChannelledManaCostPerSecond` (`both`)
    pub fn get_channelled_mana_cost_per_second(self, iLevel: i32) -> i32 { unsafe { raw::dota_cm_C_DOTA_Ability_Lua_GetChannelledManaCostPerSecond(self.0, iLevel) } }
    /// Return cooldown of this ability.
    ///
    /// VScript: `C_DOTA_Ability_Lua:GetCooldown` (`both`)
    pub fn get_cooldown(self, iLevel: i32) -> f32 { unsafe { raw::dota_cm_C_DOTA_Ability_Lua_GetCooldown(self.0, iLevel) } }
    /// Return cast range of this ability, accounting for modifiers.
    ///
    /// VScript: `C_DOTA_Ability_Lua:GetEffectiveCastRange` (`both`)
    pub fn get_effective_cast_range(self, vLocation: Vec3, hTarget: Entity) -> i32 { unsafe { raw::dota_cm_C_DOTA_Ability_Lua_GetEffectiveCastRange(self.0, vLocation.x, vLocation.y, vLocation.z, hTarget.0) } }
    /// Return gold cost at the given level (-1 is current).
    ///
    /// VScript: `C_DOTA_Ability_Lua:GetGoldCost` (`both`)
    pub fn get_gold_cost(self, iLevel: i32) -> i32 { unsafe { raw::dota_cm_C_DOTA_Ability_Lua_GetGoldCost(self.0, iLevel) } }
    /// Return health cost at the given level (-1 is current).
    ///
    /// VScript: `C_DOTA_Ability_Lua:GetHealthCost` (`both`)
    pub fn get_health_cost(self, iLevel: i32) -> i32 { unsafe { raw::dota_cm_C_DOTA_Ability_Lua_GetHealthCost(self.0, iLevel) } }
    /// Return mana cost at the given level (-1 is current).
    ///
    /// VScript: `C_DOTA_Ability_Lua:GetManaCost` (`both`)
    pub fn get_mana_cost(self, iLevel: i32) -> i32 { unsafe { raw::dota_cm_C_DOTA_Ability_Lua_GetManaCost(self.0, iLevel) } }
    /// Is this ability an Attribute Bonus.
    ///
    /// VScript: `C_DOTA_Ability_Lua:IsAttributeBonus` (`both`)
    pub fn is_attribute_bonus(self) -> bool { unsafe { raw::dota_cm_C_DOTA_Ability_Lua_IsAttributeBonus(self.0) != 0 } }
    /// Returns true if this ability can be used when not on the action panel.
    ///
    /// VScript: `C_DOTA_Ability_Lua:IsHiddenAbilityCastable` (`both`)
    pub fn is_hidden_ability_castable(self) -> bool { unsafe { raw::dota_cm_C_DOTA_Ability_Lua_IsHiddenAbilityCastable(self.0) != 0 } }
    /// Retrieve an ability by name from the unit.
    ///
    /// VScript: `C_DOTA_BaseNPC:FindAbilityByName` (`both`)
    pub fn find_ability_by_name(self, pAbilityName: &str) -> Entity { Entity(unsafe { raw::dota_cm_C_DOTA_BaseNPC_FindAbilityByName(self.0, pAbilityName.as_ptr(), pAbilityName.len()) }) }
    /// VScript: `C_DOTA_BaseNPC:GetAbilityCount` (`both`)
    pub fn get_ability_count(self) -> i32 { unsafe { raw::dota_cm_C_DOTA_BaseNPC_GetAbilityCount(self.0) } }
    /// VScript: `C_DOTA_BaseNPC:GetAttackSpeed` (`both`)
    pub fn get_attack_speed(self, bIgnoreTempAttackSpeed: bool) -> f32 { unsafe { raw::dota_cm_C_DOTA_BaseNPC_GetAttackSpeed(self.0, if bIgnoreTempAttackSpeed { 1 } else { 0 }) } }
    /// VScript: `C_DOTA_BaseNPC:GetAttacksPerSecond` (`both`)
    pub fn get_attacks_per_second(self, bIgnoreTempAttackSpeed: bool) -> f32 { unsafe { raw::dota_cm_C_DOTA_BaseNPC_GetAttacksPerSecond(self.0, if bIgnoreTempAttackSpeed { 1 } else { 0 }) } }
    /// VScript: `C_DOTA_BaseNPC:GetBaseAttackTime` (`both`)
    pub fn get_base_attack_time(self, bIgnoreModifiers: bool) -> f32 { unsafe { raw::dota_cm_C_DOTA_BaseNPC_GetBaseAttackTime(self.0, if bIgnoreModifiers { 1 } else { 0 }) } }
    /// Returns base magical armor value.
    ///
    /// VScript: `C_DOTA_BaseNPC:GetBaseMagicalResistanceValue` (`both`)
    pub fn get_base_magical_resistance_value(self) -> f32 { unsafe { raw::dota_cm_C_DOTA_BaseNPC_GetBaseMagicalResistanceValue(self.0) } }
    /// VScript: `C_DOTA_BaseNPC:GetBaseMoveSpeed` (`both`)
    pub fn get_base_move_speed(self) -> f32 { unsafe { raw::dota_cm_C_DOTA_BaseNPC_GetBaseMoveSpeed(self.0) } }
    /// Returns the size of the collision padding around the hull.
    ///
    /// VScript: `C_DOTA_BaseNPC:GetCollisionPadding` (`both`)
    pub fn get_collision_padding(self) -> f32 { unsafe { raw::dota_cm_C_DOTA_BaseNPC_GetCollisionPadding(self.0) } }
    /// VScript: `C_DOTA_BaseNPC:GetCooldownReduction` (`both`)
    pub fn get_cooldown_reduction(self) -> f32 { unsafe { raw::dota_cm_C_DOTA_BaseNPC_GetCooldownReduction(self.0) } }
    /// Gets the current vision range.
    ///
    /// VScript: `C_DOTA_BaseNPC:GetCurrentVisionRange` (`both`)
    pub fn get_current_vision_range(self) -> i32 { unsafe { raw::dota_cm_C_DOTA_BaseNPC_GetCurrentVisionRange(self.0) } }
    /// Get the maximum attack damage of this unit.
    ///
    /// VScript: `C_DOTA_BaseNPC:GetDamageMax` (`both`)
    pub fn get_damage_max(self) -> i32 { unsafe { raw::dota_cm_C_DOTA_BaseNPC_GetDamageMax(self.0) } }
    /// Get the minimum attack damage of this unit.
    ///
    /// VScript: `C_DOTA_BaseNPC:GetDamageMin` (`both`)
    pub fn get_damage_min(self) -> i32 { unsafe { raw::dota_cm_C_DOTA_BaseNPC_GetDamageMin(self.0) } }
    /// Returns the vision range after modifiers.
    ///
    /// VScript: `C_DOTA_BaseNPC:GetDayTimeVisionRange` (`both`)
    pub fn get_day_time_vision_range(self) -> i32 { unsafe { raw::dota_cm_C_DOTA_BaseNPC_GetDayTimeVisionRange(self.0) } }
    /// VScript: `C_DOTA_BaseNPC:GetHasteFactor` (`both`)
    pub fn get_haste_factor(self) -> f32 { unsafe { raw::dota_cm_C_DOTA_BaseNPC_GetHasteFactor(self.0) } }
    /// Get the current health percent of the unit.
    ///
    /// VScript: `C_DOTA_BaseNPC:GetHealthPercent` (`both`)
    pub fn get_health_percent(self) -> i32 { unsafe { raw::dota_cm_C_DOTA_BaseNPC_GetHealthPercent(self.0) } }
    /// Get the collision hull radius of this NPC.
    ///
    /// VScript: `C_DOTA_BaseNPC:GetHullRadius` (`both`)
    pub fn get_hull_radius(self) -> f32 { unsafe { raw::dota_cm_C_DOTA_BaseNPC_GetHullRadius(self.0) } }
    /// Returns speed after all modifiers.
    ///
    /// VScript: `C_DOTA_BaseNPC:GetIdealSpeed` (`both`)
    pub fn get_ideal_speed(self) -> f32 { unsafe { raw::dota_cm_C_DOTA_BaseNPC_GetIdealSpeed(self.0) } }
    /// Returns speed after all modifiers, but excluding those that reduce speed.
    ///
    /// VScript: `C_DOTA_BaseNPC:GetIdealSpeedNoSlows` (`both`)
    pub fn get_ideal_speed_no_slows(self) -> f32 { unsafe { raw::dota_cm_C_DOTA_BaseNPC_GetIdealSpeedNoSlows(self.0) } }
    /// VScript: `C_DOTA_BaseNPC:GetIncreasedAttackSpeed` (`both`)
    pub fn get_increased_attack_speed(self, bIgnoreTempAttackSpeed: bool) -> f32 { unsafe { raw::dota_cm_C_DOTA_BaseNPC_GetIncreasedAttackSpeed(self.0, if bIgnoreTempAttackSpeed { 1 } else { 0 }) } }
    /// Get the mana on this unit.
    ///
    /// VScript: `C_DOTA_BaseNPC:GetMana` (`both`)
    pub fn get_mana(self) -> f32 { unsafe { raw::dota_cm_C_DOTA_BaseNPC_GetMana(self.0) } }
    /// VScript: `C_DOTA_BaseNPC:GetManaRegen` (`both`)
    pub fn get_mana_regen(self) -> f32 { unsafe { raw::dota_cm_C_DOTA_BaseNPC_GetManaRegen(self.0) } }
    /// Get the maximum mana of this unit.
    ///
    /// VScript: `C_DOTA_BaseNPC:GetMaxMana` (`both`)
    pub fn get_max_mana(self) -> f32 { unsafe { raw::dota_cm_C_DOTA_BaseNPC_GetMaxMana(self.0) } }
    /// VScript: `C_DOTA_BaseNPC:GetModelRadius` (`both`)
    pub fn get_model_radius(self) -> f32 { unsafe { raw::dota_cm_C_DOTA_BaseNPC_GetModelRadius(self.0) } }
    /// Gets the stack count of a given modifier.
    ///
    /// VScript: `C_DOTA_BaseNPC:GetModifierStackCount` (`both`)
    pub fn get_modifier_stack_count(self, pszScriptName: &str, hCaster: Entity) -> i32 { unsafe { raw::dota_cm_C_DOTA_BaseNPC_GetModifierStackCount(self.0, pszScriptName.as_ptr(), pszScriptName.len(), hCaster.0) } }
    /// VScript: `C_DOTA_BaseNPC:GetMoveSpeedModifier` (`both`)
    pub fn get_move_speed_modifier(self, flBaseSpeed: f32, bReturnUnslowed: bool) -> f32 { unsafe { raw::dota_cm_C_DOTA_BaseNPC_GetMoveSpeedModifier(self.0, flBaseSpeed, if bReturnUnslowed { 1 } else { 0 }) } }
    /// Returns the vision range after modifiers.
    ///
    /// VScript: `C_DOTA_BaseNPC:GetNightTimeVisionRange` (`both`)
    pub fn get_night_time_vision_range(self) -> i32 { unsafe { raw::dota_cm_C_DOTA_BaseNPC_GetNightTimeVisionRange(self.0) } }
    /// VScript: `C_DOTA_BaseNPC:GetOpposingTeamNumber` (`both`)
    pub fn get_opposing_team_number(self) -> i32 { unsafe { raw::dota_cm_C_DOTA_BaseNPC_GetOpposingTeamNumber(self.0) } }
    /// Get the collision hull radius (including padding) of this NPC.
    ///
    /// VScript: `C_DOTA_BaseNPC:GetPaddedCollisionRadius` (`both`)
    pub fn get_padded_collision_radius(self) -> f32 { unsafe { raw::dota_cm_C_DOTA_BaseNPC_GetPaddedCollisionRadius(self.0) } }
    /// Returns base physical armor value.
    ///
    /// VScript: `C_DOTA_BaseNPC:GetPhysicalArmorBaseValue` (`both`)
    pub fn get_physical_armor_base_value(self) -> f32 { unsafe { raw::dota_cm_C_DOTA_BaseNPC_GetPhysicalArmorBaseValue(self.0) } }
    /// Returns current physical armor value.
    ///
    /// VScript: `C_DOTA_BaseNPC:GetPhysicalArmorValue` (`both`)
    pub fn get_physical_armor_value(self, bIgnoreBase: bool) -> f32 { unsafe { raw::dota_cm_C_DOTA_BaseNPC_GetPhysicalArmorValue(self.0, if bIgnoreBase { 1 } else { 0 }) } }
    /// Get the owner player ID for this unit.
    ///
    /// VScript: `C_DOTA_BaseNPC:GetPlayerOwnerID` (`both`)
    pub fn get_player_owner_id(self) -> i32 { unsafe { raw::dota_cm_C_DOTA_BaseNPC_GetPlayerOwnerID(self.0) } }
    /// VScript: `C_DOTA_BaseNPC:GetSecondsPerAttack` (`both`)
    pub fn get_seconds_per_attack(self, bIgnoreTempAttackSpeed: bool) -> f32 { unsafe { raw::dota_cm_C_DOTA_BaseNPC_GetSecondsPerAttack(self.0, if bIgnoreTempAttackSpeed { 1 } else { 0 }) } }
    /// Get how much gold has been spent on ability upgrades.
    ///
    /// VScript: `C_DOTA_BaseNPC:GetTotalPurchasedUpgradeGoldCost` (`both`)
    pub fn get_total_purchased_upgrade_gold_cost(self) -> i32 { unsafe { raw::dota_cm_C_DOTA_BaseNPC_GetTotalPurchasedUpgradeGoldCost(self.0) } }
    /// VScript: `C_DOTA_BaseNPC:HasAttackCapability` (`both`)
    pub fn has_attack_capability(self) -> bool { unsafe { raw::dota_cm_C_DOTA_BaseNPC_HasAttackCapability(self.0) != 0 } }
    /// VScript: `C_DOTA_BaseNPC:HasFlyMovementCapability` (`both`)
    pub fn has_fly_movement_capability(self) -> bool { unsafe { raw::dota_cm_C_DOTA_BaseNPC_HasFlyMovementCapability(self.0) != 0 } }
    /// VScript: `C_DOTA_BaseNPC:HasFlyingVision` (`both`)
    pub fn has_flying_vision(self) -> bool { unsafe { raw::dota_cm_C_DOTA_BaseNPC_HasFlyingVision(self.0) != 0 } }
    /// VScript: `C_DOTA_BaseNPC:HasGroundMovementCapability` (`both`)
    pub fn has_ground_movement_capability(self) -> bool { unsafe { raw::dota_cm_C_DOTA_BaseNPC_HasGroundMovementCapability(self.0) != 0 } }
    /// See whether this unit has an item by name.
    ///
    /// VScript: `C_DOTA_BaseNPC:HasItemInInventory` (`both`)
    pub fn has_item_in_inventory(self, pItemName: &str) -> bool { unsafe { raw::dota_cm_C_DOTA_BaseNPC_HasItemInInventory(self.0, pItemName.as_ptr(), pItemName.len()) != 0 } }
    /// Sees if this unit has a given modifier.
    ///
    /// VScript: `C_DOTA_BaseNPC:HasModifier` (`both`)
    pub fn has_modifier(self, pszScriptName: &str) -> bool { unsafe { raw::dota_cm_C_DOTA_BaseNPC_HasModifier(self.0, pszScriptName.as_ptr(), pszScriptName.len()) != 0 } }
    /// VScript: `C_DOTA_BaseNPC:HasMovementCapability` (`both`)
    pub fn has_movement_capability(self) -> bool { unsafe { raw::dota_cm_C_DOTA_BaseNPC_HasMovementCapability(self.0) != 0 } }
    /// VScript: `C_DOTA_BaseNPC:HasScepter` (`both`)
    pub fn has_scepter(self) -> bool { unsafe { raw::dota_cm_C_DOTA_BaseNPC_HasScepter(self.0) != 0 } }
    /// Is this unit an Ancient?
    ///
    /// VScript: `C_DOTA_BaseNPC:IsAncient` (`both`)
    pub fn is_ancient(self) -> bool { unsafe { raw::dota_cm_C_DOTA_BaseNPC_IsAncient(self.0) != 0 } }
    /// VScript: `C_DOTA_BaseNPC:IsAttackImmune` (`both`)
    pub fn is_attack_immune(self) -> bool { unsafe { raw::dota_cm_C_DOTA_BaseNPC_IsAttackImmune(self.0) != 0 } }
    /// Is this unit a Barracks?
    ///
    /// VScript: `C_DOTA_BaseNPC:IsBarracks` (`both`)
    pub fn is_barracks(self) -> bool { unsafe { raw::dota_cm_C_DOTA_BaseNPC_IsBarracks(self.0) != 0 } }
    /// VScript: `C_DOTA_BaseNPC:IsBlind` (`both`)
    pub fn is_blind(self) -> bool { unsafe { raw::dota_cm_C_DOTA_BaseNPC_IsBlind(self.0) != 0 } }
    /// Is this unit a boss?
    ///
    /// VScript: `C_DOTA_BaseNPC:IsBoss` (`both`)
    pub fn is_boss(self) -> bool { unsafe { raw::dota_cm_C_DOTA_BaseNPC_IsBoss(self.0) != 0 } }
    /// Is this unit a building?
    ///
    /// VScript: `C_DOTA_BaseNPC:IsBuilding` (`both`)
    pub fn is_building(self) -> bool { unsafe { raw::dota_cm_C_DOTA_BaseNPC_IsBuilding(self.0) != 0 } }
    /// VScript: `C_DOTA_BaseNPC:IsCommandRestricted` (`both`)
    pub fn is_command_restricted(self) -> bool { unsafe { raw::dota_cm_C_DOTA_BaseNPC_IsCommandRestricted(self.0) != 0 } }
    /// Is this unit a considered a hero for targeting purposes?
    ///
    /// VScript: `C_DOTA_BaseNPC:IsConsideredHero` (`both`)
    pub fn is_considered_hero(self) -> bool { unsafe { raw::dota_cm_C_DOTA_BaseNPC_IsConsideredHero(self.0) != 0 } }
    /// Is this unit controlled by any non-bot player?
    ///
    /// VScript: `C_DOTA_BaseNPC:IsControllableByAnyPlayer` (`both`)
    pub fn is_controllable_by_any_player(self) -> bool { unsafe { raw::dota_cm_C_DOTA_BaseNPC_IsControllableByAnyPlayer(self.0) != 0 } }
    /// Is this unit a courier?
    ///
    /// VScript: `C_DOTA_BaseNPC:IsCourier` (`both`)
    pub fn is_courier(self) -> bool { unsafe { raw::dota_cm_C_DOTA_BaseNPC_IsCourier(self.0) != 0 } }
    /// Is this a Creature type NPC?
    ///
    /// VScript: `C_DOTA_BaseNPC:IsCreature` (`both`)
    pub fn is_creature(self) -> bool { unsafe { raw::dota_cm_C_DOTA_BaseNPC_IsCreature(self.0) != 0 } }
    /// Is this unit a creep?
    ///
    /// VScript: `C_DOTA_BaseNPC:IsCreep` (`both`)
    pub fn is_creep(self) -> bool { unsafe { raw::dota_cm_C_DOTA_BaseNPC_IsCreep(self.0) != 0 } }
    /// Is this unit a creep hero?
    ///
    /// VScript: `C_DOTA_BaseNPC:IsCreepHero` (`both`)
    pub fn is_creep_hero(self) -> bool { unsafe { raw::dota_cm_C_DOTA_BaseNPC_IsCreepHero(self.0) != 0 } }
    /// VScript: `C_DOTA_BaseNPC:IsDebuffImmune` (`both`)
    pub fn is_debuff_immune(self) -> bool { unsafe { raw::dota_cm_C_DOTA_BaseNPC_IsDebuffImmune(self.0) != 0 } }
    /// VScript: `C_DOTA_BaseNPC:IsDisarmed` (`both`)
    pub fn is_disarmed(self) -> bool { unsafe { raw::dota_cm_C_DOTA_BaseNPC_IsDisarmed(self.0) != 0 } }
    /// VScript: `C_DOTA_BaseNPC:IsDominated` (`both`)
    pub fn is_dominated(self) -> bool { unsafe { raw::dota_cm_C_DOTA_BaseNPC_IsDominated(self.0) != 0 } }
    /// VScript: `C_DOTA_BaseNPC:IsEvadeDisabled` (`both`)
    pub fn is_evade_disabled(self) -> bool { unsafe { raw::dota_cm_C_DOTA_BaseNPC_IsEvadeDisabled(self.0) != 0 } }
    /// VScript: `C_DOTA_BaseNPC:IsFeared` (`both`)
    pub fn is_feared(self) -> bool { unsafe { raw::dota_cm_C_DOTA_BaseNPC_IsFeared(self.0) != 0 } }
    /// Is this unit an Ancient?
    ///
    /// VScript: `C_DOTA_BaseNPC:IsFort` (`both`)
    pub fn is_fort(self) -> bool { unsafe { raw::dota_cm_C_DOTA_BaseNPC_IsFort(self.0) != 0 } }
    /// VScript: `C_DOTA_BaseNPC:IsFrozen` (`both`)
    pub fn is_frozen(self) -> bool { unsafe { raw::dota_cm_C_DOTA_BaseNPC_IsFrozen(self.0) != 0 } }
    /// Is this a hero or hero illusion?
    ///
    /// VScript: `C_DOTA_BaseNPC:IsHero` (`both`)
    pub fn is_hero(self) -> bool { unsafe { raw::dota_cm_C_DOTA_BaseNPC_IsHero(self.0) != 0 } }
    /// VScript: `C_DOTA_BaseNPC:IsHexed` (`both`)
    pub fn is_hexed(self) -> bool { unsafe { raw::dota_cm_C_DOTA_BaseNPC_IsHexed(self.0) != 0 } }
    /// VScript: `C_DOTA_BaseNPC:IsIllusion` (`both`)
    pub fn is_illusion(self) -> bool { unsafe { raw::dota_cm_C_DOTA_BaseNPC_IsIllusion(self.0) != 0 } }
    /// Does this unit have an inventory.
    ///
    /// VScript: `C_DOTA_BaseNPC:IsInventoryEnabled` (`client`)
    pub fn is_inventory_enabled(self) -> bool { unsafe { raw::dota_cm_C_DOTA_BaseNPC_IsInventoryEnabled(self.0) != 0 } }
    /// VScript: `C_DOTA_BaseNPC:IsInvisible` (`both`)
    pub fn is_invisible(self) -> bool { unsafe { raw::dota_cm_C_DOTA_BaseNPC_IsInvisible(self.0) != 0 } }
    /// VScript: `C_DOTA_BaseNPC:IsInvulnerable` (`both`)
    pub fn is_invulnerable(self) -> bool { unsafe { raw::dota_cm_C_DOTA_BaseNPC_IsInvulnerable(self.0) != 0 } }
    /// VScript: `C_DOTA_BaseNPC:IsLowAttackPriority` (`both`)
    pub fn is_low_attack_priority(self) -> bool { unsafe { raw::dota_cm_C_DOTA_BaseNPC_IsLowAttackPriority(self.0) != 0 } }
    /// VScript: `C_DOTA_BaseNPC:IsMagicImmune` (`both`)
    pub fn is_magic_immune(self) -> bool { unsafe { raw::dota_cm_C_DOTA_BaseNPC_IsMagicImmune(self.0) != 0 } }
    /// Is this unit moving?
    ///
    /// VScript: `C_DOTA_BaseNPC:IsMoving` (`both`)
    pub fn is_moving(self) -> bool { unsafe { raw::dota_cm_C_DOTA_BaseNPC_IsMoving(self.0) != 0 } }
    /// VScript: `C_DOTA_BaseNPC:IsMuted` (`both`)
    pub fn is_muted(self) -> bool { unsafe { raw::dota_cm_C_DOTA_BaseNPC_IsMuted(self.0) != 0 } }
    /// Is this a neutral?
    ///
    /// VScript: `C_DOTA_BaseNPC:IsNeutralUnitType` (`both`)
    pub fn is_neutral_unit_type(self) -> bool { unsafe { raw::dota_cm_C_DOTA_BaseNPC_IsNeutralUnitType(self.0) != 0 } }
    /// VScript: `C_DOTA_BaseNPC:IsNightmared` (`both`)
    pub fn is_nightmared(self) -> bool { unsafe { raw::dota_cm_C_DOTA_BaseNPC_IsNightmared(self.0) != 0 } }
    /// Is this unit a ward-type unit?
    ///
    /// VScript: `C_DOTA_BaseNPC:IsOther` (`both`)
    pub fn is_other(self) -> bool { unsafe { raw::dota_cm_C_DOTA_BaseNPC_IsOther(self.0) != 0 } }
    /// VScript: `C_DOTA_BaseNPC:IsOutOfGame` (`both`)
    pub fn is_out_of_game(self) -> bool { unsafe { raw::dota_cm_C_DOTA_BaseNPC_IsOutOfGame(self.0) != 0 } }
    /// Is this unit owned by any non-bot player?
    ///
    /// VScript: `C_DOTA_BaseNPC:IsOwnedByAnyPlayer` (`both`)
    pub fn is_owned_by_any_player(self) -> bool { unsafe { raw::dota_cm_C_DOTA_BaseNPC_IsOwnedByAnyPlayer(self.0) != 0 } }
    /// Is this a phantom unit?
    ///
    /// VScript: `C_DOTA_BaseNPC:IsPhantom` (`both`)
    pub fn is_phantom(self) -> bool { unsafe { raw::dota_cm_C_DOTA_BaseNPC_IsPhantom(self.0) != 0 } }
    /// Is this unit a ranged attacker?
    ///
    /// VScript: `C_DOTA_BaseNPC:IsRangedAttacker` (`both`)
    pub fn is_ranged_attacker(self) -> bool { unsafe { raw::dota_cm_C_DOTA_BaseNPC_IsRangedAttacker(self.0) != 0 } }
    /// Is this a real hero?
    ///
    /// VScript: `C_DOTA_BaseNPC:IsRealHero` (`both`)
    pub fn is_real_hero(self) -> bool { unsafe { raw::dota_cm_C_DOTA_BaseNPC_IsRealHero(self.0) != 0 } }
    /// VScript: `C_DOTA_BaseNPC:IsRooted` (`both`)
    pub fn is_rooted(self) -> bool { unsafe { raw::dota_cm_C_DOTA_BaseNPC_IsRooted(self.0) != 0 } }
    /// VScript: `C_DOTA_BaseNPC:IsSilenced` (`both`)
    pub fn is_silenced(self) -> bool { unsafe { raw::dota_cm_C_DOTA_BaseNPC_IsSilenced(self.0) != 0 } }
    /// VScript: `C_DOTA_BaseNPC:IsSpeciallyDeniable` (`both`)
    pub fn is_specially_deniable(self) -> bool { unsafe { raw::dota_cm_C_DOTA_BaseNPC_IsSpeciallyDeniable(self.0) != 0 } }
    /// VScript: `C_DOTA_BaseNPC:IsSpeciallyUndeniable` (`both`)
    pub fn is_specially_undeniable(self) -> bool { unsafe { raw::dota_cm_C_DOTA_BaseNPC_IsSpeciallyUndeniable(self.0) != 0 } }
    /// VScript: `C_DOTA_BaseNPC:IsStrongIllusion` (`both`)
    pub fn is_strong_illusion(self) -> bool { unsafe { raw::dota_cm_C_DOTA_BaseNPC_IsStrongIllusion(self.0) != 0 } }
    /// VScript: `C_DOTA_BaseNPC:IsStunned` (`both`)
    pub fn is_stunned(self) -> bool { unsafe { raw::dota_cm_C_DOTA_BaseNPC_IsStunned(self.0) != 0 } }
    /// Is this unit summoned?
    ///
    /// VScript: `C_DOTA_BaseNPC:IsSummoned` (`both`)
    pub fn is_summoned(self) -> bool { unsafe { raw::dota_cm_C_DOTA_BaseNPC_IsSummoned(self.0) != 0 } }
    /// VScript: `C_DOTA_BaseNPC:IsTaunted` (`both`)
    pub fn is_taunted(self) -> bool { unsafe { raw::dota_cm_C_DOTA_BaseNPC_IsTaunted(self.0) != 0 } }
    /// Is this a tower?
    ///
    /// VScript: `C_DOTA_BaseNPC:IsTower` (`both`)
    pub fn is_tower(self) -> bool { unsafe { raw::dota_cm_C_DOTA_BaseNPC_IsTower(self.0) != 0 } }
    /// VScript: `C_DOTA_BaseNPC:IsUnselectable` (`both`)
    pub fn is_unselectable(self) -> bool { unsafe { raw::dota_cm_C_DOTA_BaseNPC_IsUnselectable(self.0) != 0 } }
    /// VScript: `C_DOTA_BaseNPC:IsUntargetable` (`client`)
    pub fn is_untargetable(self) -> bool { unsafe { raw::dota_cm_C_DOTA_BaseNPC_IsUntargetable(self.0) != 0 } }
    /// VScript: `C_DOTA_BaseNPC:IsUntargetableFrom` (`both`)
    pub fn is_untargetable_from(self, pTargettingSource: Entity) -> bool { unsafe { raw::dota_cm_C_DOTA_BaseNPC_IsUntargetableFrom(self.0, pTargettingSource.0) != 0 } }
    /// VScript: `C_DOTA_BaseNPC:NoHealthBar` (`both`)
    pub fn no_health_bar(self) -> bool { unsafe { raw::dota_cm_C_DOTA_BaseNPC_NoHealthBar(self.0) != 0 } }
    /// VScript: `C_DOTA_BaseNPC:NoTeamMoveTo` (`both`)
    pub fn no_team_move_to(self) -> bool { unsafe { raw::dota_cm_C_DOTA_BaseNPC_NoTeamMoveTo(self.0) != 0 } }
    /// VScript: `C_DOTA_BaseNPC:NoTeamSelect` (`both`)
    pub fn no_team_select(self) -> bool { unsafe { raw::dota_cm_C_DOTA_BaseNPC_NoTeamSelect(self.0) != 0 } }
    /// VScript: `C_DOTA_BaseNPC:NoUnitCollision` (`both`)
    pub fn no_unit_collision(self) -> bool { unsafe { raw::dota_cm_C_DOTA_BaseNPC_NoUnitCollision(self.0) != 0 } }
    /// VScript: `C_DOTA_BaseNPC:NotOnMinimap` (`both`)
    pub fn not_on_minimap(self) -> bool { unsafe { raw::dota_cm_C_DOTA_BaseNPC_NotOnMinimap(self.0) != 0 } }
    /// VScript: `C_DOTA_BaseNPC:NotOnMinimapForEnemies` (`both`)
    pub fn not_on_minimap_for_enemies(self) -> bool { unsafe { raw::dota_cm_C_DOTA_BaseNPC_NotOnMinimapForEnemies(self.0) != 0 } }
    /// VScript: `C_DOTA_BaseNPC:PassivesDisabled` (`both`)
    pub fn passives_disabled(self) -> bool { unsafe { raw::dota_cm_C_DOTA_BaseNPC_PassivesDisabled(self.0) != 0 } }
    /// VScript: `C_DOTA_BaseNPC:ProvidesVision` (`both`)
    pub fn provides_vision(self) -> bool { unsafe { raw::dota_cm_C_DOTA_BaseNPC_ProvidesVision(self.0) != 0 } }
    /// Gets this unit's attack range after all modifiers.
    ///
    /// VScript: `C_DOTA_BaseNPC:Script_GetAttackRange` (`both`)
    pub fn script_get_attack_range(self) -> f32 { unsafe { raw::dota_cm_C_DOTA_BaseNPC_Script_GetAttackRange(self.0) } }
    /// Returns current magical armor value.
    ///
    /// VScript: `C_DOTA_BaseNPC:Script_GetMagicalArmorValue` (`both`)
    pub fn script_get_magical_armor_value(self, inflictor: Entity) -> f32 { unsafe { raw::dota_cm_C_DOTA_BaseNPC_Script_GetMagicalArmorValue(self.0, inflictor.0) } }
    /// VScript: `C_DOTA_BaseNPC:Script_IsDeniable` (`both`)
    pub fn script_is_deniable(self) -> bool { unsafe { raw::dota_cm_C_DOTA_BaseNPC_Script_IsDeniable(self.0) != 0 } }
    /// Can the unit respawn?
    ///
    /// VScript: `C_DOTA_BaseNPC:UnitCanRespawn` (`both`)
    pub fn unit_can_respawn(self) -> bool { unsafe { raw::dota_cm_C_DOTA_BaseNPC_UnitCanRespawn(self.0) != 0 } }
    /// VScript: `C_DOTA_BaseNPC_Hero:GetAgility` (`both`)
    pub fn get_agility(self) -> f32 { unsafe { raw::dota_cm_C_DOTA_BaseNPC_Hero_GetAgility(self.0) } }
    /// VScript: `C_DOTA_BaseNPC_Hero:GetHeroFacetID` (`both`)
    pub fn get_hero_facet_id(self) -> i32 { unsafe { raw::dota_cm_C_DOTA_BaseNPC_Hero_GetHeroFacetID(self.0) } }
    /// VScript: `C_DOTA_BaseNPC_Hero:GetIntellect` (`both`)
    pub fn get_intellect(self, bSkipNoConsume: bool) -> f32 { unsafe { raw::dota_cm_C_DOTA_BaseNPC_Hero_GetIntellect(self.0, if bSkipNoConsume { 1 } else { 0 }) } }
    /// VScript: `C_DOTA_BaseNPC_Hero:GetStrength` (`both`)
    pub fn get_strength(self) -> f32 { unsafe { raw::dota_cm_C_DOTA_BaseNPC_Hero_GetStrength(self.0) } }
    /// VScript: `C_DOTA_Item:CanOnlyPlayerHeroPickup` (`client`)
    pub fn can_only_player_hero_pickup(self) -> bool { unsafe { raw::dota_cm_C_DOTA_Item_CanOnlyPlayerHeroPickup(self.0) != 0 } }
    /// Get the number of charges this item currently has.
    ///
    /// VScript: `C_DOTA_Item:GetCurrentCharges` (`both`)
    pub fn get_current_charges(self) -> i32 { unsafe { raw::dota_cm_C_DOTA_Item_GetCurrentCharges(self.0) } }
    /// Get the initial number of charges this item has.
    ///
    /// VScript: `C_DOTA_Item:GetInitialCharges` (`both`)
    pub fn get_initial_charges(self) -> i32 { unsafe { raw::dota_cm_C_DOTA_Item_GetInitialCharges(self.0) } }
    /// VScript: `C_DOTA_Item:GetItemSlot` (`both`)
    pub fn get_item_slot(self) -> i32 { unsafe { raw::dota_cm_C_DOTA_Item_GetItemSlot(self.0) } }
    /// Get the number of secondary charges this item currently has.
    ///
    /// VScript: `C_DOTA_Item:GetSecondaryCharges` (`both`)
    pub fn get_secondary_charges(self) -> i32 { unsafe { raw::dota_cm_C_DOTA_Item_GetSecondaryCharges(self.0) } }
    /// VScript: `C_DOTA_Item:GetShareability` (`both`)
    pub fn get_shareability(self) -> i32 { unsafe { raw::dota_cm_C_DOTA_Item_GetShareability(self.0) } }
    /// VScript: `C_DOTA_Item:IsAlertableItem` (`both`)
    pub fn is_alertable_item(self) -> bool { unsafe { raw::dota_cm_C_DOTA_Item_IsAlertableItem(self.0) != 0 } }
    /// VScript: `C_DOTA_Item:IsCastOnPickup` (`both`)
    pub fn is_cast_on_pickup(self) -> bool { unsafe { raw::dota_cm_C_DOTA_Item_IsCastOnPickup(self.0) != 0 } }
    /// VScript: `C_DOTA_Item:IsDisassemblable` (`both`)
    pub fn is_disassemblable(self) -> bool { unsafe { raw::dota_cm_C_DOTA_Item_IsDisassemblable(self.0) != 0 } }
    /// VScript: `C_DOTA_Item:IsDroppable` (`both`)
    pub fn is_droppable(self) -> bool { unsafe { raw::dota_cm_C_DOTA_Item_IsDroppable(self.0) != 0 } }
    /// VScript: `C_DOTA_Item:IsInBackpack` (`both`)
    pub fn is_in_backpack(self) -> bool { unsafe { raw::dota_cm_C_DOTA_Item_IsInBackpack(self.0) != 0 } }
    /// VScript: `C_DOTA_Item:IsKillable` (`both`)
    pub fn is_killable(self) -> bool { unsafe { raw::dota_cm_C_DOTA_Item_IsKillable(self.0) != 0 } }
    /// VScript: `C_DOTA_Item:IsPurchasable` (`both`)
    pub fn is_purchasable(self) -> bool { unsafe { raw::dota_cm_C_DOTA_Item_IsPurchasable(self.0) != 0 } }
    /// VScript: `C_DOTA_Item:IsRecipe` (`both`)
    pub fn is_recipe(self) -> bool { unsafe { raw::dota_cm_C_DOTA_Item_IsRecipe(self.0) != 0 } }
    /// VScript: `C_DOTA_Item:IsRecipeGenerated` (`both`)
    pub fn is_recipe_generated(self) -> bool { unsafe { raw::dota_cm_C_DOTA_Item_IsRecipeGenerated(self.0) != 0 } }
    /// VScript: `C_DOTA_Item:IsSellable` (`both`)
    pub fn is_sellable(self) -> bool { unsafe { raw::dota_cm_C_DOTA_Item_IsSellable(self.0) != 0 } }
    /// VScript: `C_DOTA_Item:IsStackable` (`both`)
    pub fn is_stackable(self) -> bool { unsafe { raw::dota_cm_C_DOTA_Item_IsStackable(self.0) != 0 } }
    /// VScript: `C_DOTA_Item:RequiresCharges` (`both`)
    pub fn requires_charges(self) -> bool { unsafe { raw::dota_cm_C_DOTA_Item_RequiresCharges(self.0) != 0 } }
    /// Set the message on this entity.
    ///
    /// VScript: `C_PointWorldText:SetMessage` (`both`)
    pub fn set_message(self, pMessage: &str) { unsafe { raw::dota_cm_C_PointWorldText_SetMessage(self.0, pMessage.as_ptr(), pMessage.len()) } }
    /// Returns the player who issued this console command.
    ///
    /// VScript: `Convars:GetCommandClient` (`both`)
    pub fn get_command_client(self) -> Entity { Entity(unsafe { raw::dota_cm_Convars_GetCommandClient(self.0) }) }
    /// Returns the DOTA player who issued this console command.
    ///
    /// VScript: `Convars:GetDOTACommandClient` (`both`)
    pub fn get_dota_command_client(self) -> Entity { Entity(unsafe { raw::dota_cm_Convars_GetDOTACommandClient(self.0) }) }
    /// Register a console command.
    ///
    /// VScript: `Convars:RegisterCommand` (`both`)
    pub fn register_command(self, arg1: &str, arg2: Entity, arg3: &str, arg4: i32) { unsafe { raw::dota_cm_Convars_RegisterCommand(self.0, arg1.as_ptr(), arg1.len(), arg2.0, arg3.as_ptr(), arg3.len(), arg4) } }
    /// Register a new console variable.
    ///
    /// VScript: `Convars:RegisterConvar` (`both`)
    pub fn register_convar(self, arg1: &str, arg2: &str, arg3: &str, arg4: i32) { unsafe { raw::dota_cm_Convars_RegisterConvar(self.0, arg1.as_ptr(), arg1.len(), arg2.as_ptr(), arg2.len(), arg3.as_ptr(), arg3.len(), arg4) } }
    /// Sets the value of the convar to the bool.
    ///
    /// VScript: `Convars:SetBool` (`both`)
    pub fn set_bool(self, arg1: &str, arg2: bool) { unsafe { raw::dota_cm_Convars_SetBool(self.0, arg1.as_ptr(), arg1.len(), if arg2 { 1 } else { 0 }) } }
    /// Sets the value of the convar to the float.
    ///
    /// VScript: `Convars:SetFloat` (`both`)
    pub fn set_float(self, arg1: &str, arg2: f32) { unsafe { raw::dota_cm_Convars_SetFloat(self.0, arg1.as_ptr(), arg1.len(), arg2) } }
    /// Sets the value of the convar to the int.
    ///
    /// VScript: `Convars:SetInt` (`both`)
    pub fn set_int(self, arg1: &str, arg2: i32) { unsafe { raw::dota_cm_Convars_SetInt(self.0, arg1.as_ptr(), arg1.len(), arg2) } }
    /// Sets the value of the convar to the string.
    ///
    /// VScript: `Convars:SetStr` (`both`)
    pub fn set_str(self, arg1: &str, arg2: &str) { unsafe { raw::dota_cm_Convars_SetStr(self.0, arg1.as_ptr(), arg1.len(), arg2.as_ptr(), arg2.len()) } }
}

pub mod dota_enums {
    pub const ABILITY_TYPE_ATTRIBUTES: i32 = 2;
    pub const ABILITY_TYPE_BASIC: i32 = 0;
    pub const ABILITY_TYPE_HIDDEN: i32 = 3;
    pub const ABILITY_TYPE_ULTIMATE: i32 = 1;
    pub const ABILITY_CANNOT_BE_UPGRADED_AT_MAX: i32 = 2;
    pub const ABILITY_CANNOT_BE_UPGRADED_NOT_UPGRADABLE: i32 = 1;
    pub const ABILITY_CANNOT_BE_UPGRADED_REQUIRES_LEVEL: i32 = 3;
    pub const ABILITY_CAN_BE_UPGRADED: i32 = 0;
    pub const ABILITY_NOT_LEARNABLE: i32 = 4;
    pub const DOTA_ATTRIBUTE_AGILITY_ARMOR: i32 = 4;
    pub const DOTA_ATTRIBUTE_AGILITY_ATTACK_SPEED: i32 = 5;
    pub const DOTA_ATTRIBUTE_AGILITY_DAMAGE: i32 = 3;
    pub const DOTA_ATTRIBUTE_ALL_DAMAGE: i32 = 10;
    pub const DOTA_ATTRIBUTE_INTELLIGENCE_DAMAGE: i32 = 6;
    pub const DOTA_ATTRIBUTE_INTELLIGENCE_MAGIC_RESIST: i32 = 9;
    pub const DOTA_ATTRIBUTE_INTELLIGENCE_MANA: i32 = 7;
    pub const DOTA_ATTRIBUTE_INTELLIGENCE_MANA_REGEN: i32 = 8;
    pub const DOTA_ATTRIBUTE_STRENGTH_DAMAGE: i32 = 0;
    pub const DOTA_ATTRIBUTE_STRENGTH_HP: i32 = 1;
    pub const DOTA_ATTRIBUTE_STRENGTH_HP_REGEN: i32 = 2;
    pub const DOTA_ATTRIBUTE_AGILITY: i32 = 1;
    pub const DOTA_ATTRIBUTE_ALL: i32 = 3;
    pub const DOTA_ATTRIBUTE_INTELLECT: i32 = 2;
    pub const DOTA_ATTRIBUTE_INVALID: i32 = -1;
    pub const DOTA_ATTRIBUTE_MAX: i32 = 4;
    pub const DOTA_ATTRIBUTE_STRENGTH: i32 = 0;
    pub const DOTA_CLICK_BEHAVIOR_ATTACK: i32 = 2;
    pub const DOTA_CLICK_BEHAVIOR_CAST: i32 = 3;
    pub const DOTA_CLICK_BEHAVIOR_DRAG: i32 = 6;
    pub const DOTA_CLICK_BEHAVIOR_DROP_ITEM: i32 = 4;
    pub const DOTA_CLICK_BEHAVIOR_DROP_SHOP_ITEM: i32 = 5;
    pub const DOTA_CLICK_BEHAVIOR_LAST: i32 = 12;
    pub const DOTA_CLICK_BEHAVIOR_LEARN_ABILITY: i32 = 7;
    pub const DOTA_CLICK_BEHAVIOR_MOVE: i32 = 1;
    pub const DOTA_CLICK_BEHAVIOR_NONE: i32 = 0;
    pub const DOTA_CLICK_BEHAVIOR_PATROL: i32 = 8;
    pub const DOTA_CLICK_BEHAVIOR_RADAR: i32 = 11;
    pub const DOTA_CLICK_BEHAVIOR_UNUSED: i32 = 10;
    pub const DOTA_CLICK_BEHAVIOR_VECTOR_CAST: i32 = 9;
    pub const DOTA_ABILITY_SPEAK_CAST: i32 = 1;
    pub const DOTA_ABILITY_SPEAK_START_ACTION_PHASE: i32 = 0;
    pub const k_ECustomCameraEventFlags_FadeIn: i32 = 1024;
    pub const k_ECustomCameraEventFlags_FadeOut: i32 = 512;
    pub const k_ECustomCameraEventFlags_LetterboxOff: i32 = 4096;
    pub const k_ECustomCameraEventFlags_LetterboxOn: i32 = 2048;
    pub const k_ECustomCameraEventFlags_Lock: i32 = 32;
    pub const k_ECustomCameraEventFlags_Pitch: i32 = 8;
    pub const k_ECustomCameraEventFlags_Position: i32 = 2;
    pub const k_ECustomCameraEventFlags_PositionPlayerHero: i32 = 4;
    pub const k_ECustomCameraEventFlags_ResetDefault: i32 = 128;
    pub const k_ECustomCameraEventFlags_SpecificPlayer: i32 = 256;
    pub const k_ECustomCameraEventFlags_Unlock: i32 = 64;
    pub const k_ECustomCameraEventFlags_Yaw: i32 = 16;
    pub const k_ECustomCameraEventFlags_Zoom: i32 = 1;
    pub const DOTA_DEFAULT_MAX_TEAM: i32 = 5;
    pub const DOTA_DEFAULT_MAX_TEAM_PLAYERS: i32 = 10;
    pub const DOTA_MAX_PLAYERS: i32 = 64;
    pub const DOTA_MAX_PLAYER_TEAMS: i32 = 10;
    pub const DOTA_MAX_SPECTATOR_LOBBY_SIZE: i32 = 15;
    pub const DOTA_MAX_SPECTATOR_TEAM_SIZE: i32 = 40;
    pub const DOTA_MAX_TEAM: i32 = 24;
    pub const DOTA_MAX_TEAM_PLAYERS: i32 = 24;
    pub const MODIFIER_ATTRIBUTE_AURA_PRIORITY: i32 = 8;
    pub const MODIFIER_ATTRIBUTE_DUPLICATED: i32 = 32;
    pub const MODIFIER_ATTRIBUTE_IGNORE_DODGE: i32 = 16;
    pub const MODIFIER_ATTRIBUTE_IGNORE_INVULNERABLE: i32 = 4;
    pub const MODIFIER_ATTRIBUTE_MULTIPLE: i32 = 2;
    pub const MODIFIER_ATTRIBUTE_NONE: i32 = 0;
    pub const MODIFIER_ATTRIBUTE_PERMANENT: i32 = 1;
    pub const DOTA_SPEECH_BAD_TEAM: i32 = 7;
    pub const DOTA_SPEECH_GOOD_TEAM: i32 = 6;
    pub const DOTA_SPEECH_RECIPIENT_TYPE_MAX: i32 = 10;
    pub const DOTA_SPEECH_SPECTATOR: i32 = 8;
    pub const DOTA_SPEECH_USER_ALL: i32 = 5;
    pub const DOTA_SPEECH_USER_INVALID: i32 = 0;
    pub const DOTA_SPEECH_USER_NEARBY: i32 = 4;
    pub const DOTA_SPEECH_USER_SINGLE: i32 = 1;
    pub const DOTA_SPEECH_USER_TEAM: i32 = 2;
    pub const DOTA_SPEECH_USER_TEAM_NEARBY: i32 = 3;
    pub const DOTA_SPEECH_USER_TEAM_NOSPECTATOR: i32 = 9;
    pub const DOTA_TEAM_BADGUYS: i32 = 3;
    pub const DOTA_TEAM_COUNT: i32 = 15;
    pub const DOTA_TEAM_CUSTOM_1: i32 = 6;
    pub const DOTA_TEAM_CUSTOM_2: i32 = 7;
    pub const DOTA_TEAM_CUSTOM_3: i32 = 8;
    pub const DOTA_TEAM_CUSTOM_4: i32 = 9;
    pub const DOTA_TEAM_CUSTOM_5: i32 = 10;
    pub const DOTA_TEAM_CUSTOM_6: i32 = 11;
    pub const DOTA_TEAM_CUSTOM_7: i32 = 12;
    pub const DOTA_TEAM_CUSTOM_8: i32 = 13;
    pub const DOTA_TEAM_CUSTOM_COUNT: i32 = 8;
    pub const DOTA_TEAM_CUSTOM_MAX: i32 = 13;
    pub const DOTA_TEAM_CUSTOM_MIN: i32 = 6;
    pub const DOTA_TEAM_DRAFT_POOL: i32 = 14;
    pub const DOTA_TEAM_FIRST: i32 = 2;
    pub const DOTA_TEAM_GOODGUYS: i32 = 2;
    pub const DOTA_TEAM_NEUTRALS: i32 = 4;
    pub const DOTA_TEAM_NOTEAM: i32 = 5;
    pub const DOTA_ABILITY_BEHAVIOR_AFFECTED_BY_MUTE: i32 = 0;
    pub const DOTA_ABILITY_BEHAVIOR_ALT_CASTABLE: i32 = 0;
    pub const DOTA_ABILITY_BEHAVIOR_AOE: i32 = 32;
    pub const DOTA_ABILITY_BEHAVIOR_ATTACK: i32 = 131072;
    pub const DOTA_ABILITY_BEHAVIOR_AURA: i32 = 65536;
    pub const DOTA_ABILITY_BEHAVIOR_AUTOCAST: i32 = 4096;
    pub const DOTA_ABILITY_BEHAVIOR_CAN_SELF_CAST: i32 = 0;
    pub const DOTA_ABILITY_BEHAVIOR_CHANNELLED: i32 = 128;
    pub const DOTA_ABILITY_BEHAVIOR_DIRECTIONAL: i32 = 1024;
    pub const DOTA_ABILITY_BEHAVIOR_DIRECT_KEYBIND: i32 = 0;
    pub const DOTA_ABILITY_BEHAVIOR_DONT_ALERT_TARGET: i32 = 16777216;
    pub const DOTA_ABILITY_BEHAVIOR_DONT_CANCEL_CHANNEL: i32 = 536870912;
    pub const DOTA_ABILITY_BEHAVIOR_DONT_CANCEL_MOVEMENT: i32 = 8388608;
    pub const DOTA_ABILITY_BEHAVIOR_DONT_PROC_OTHER_ABILITIES: i32 = 0;
    pub const DOTA_ABILITY_BEHAVIOR_DONT_RESUME_ATTACK: i32 = 33554432;
    pub const DOTA_ABILITY_BEHAVIOR_DONT_RESUME_MOVEMENT: i32 = 262144;
    pub const DOTA_ABILITY_BEHAVIOR_FORCE_KEYBIND: i32 = 0;
    pub const DOTA_ABILITY_BEHAVIOR_FORCE_NO_INNATE_UI: i32 = 0;
    pub const DOTA_ABILITY_BEHAVIOR_FREE_DRAW_TARGETING: i32 = 0;
    pub const DOTA_ABILITY_BEHAVIOR_HAS_DETAILS_UI: i32 = 0;
    pub const DOTA_ABILITY_BEHAVIOR_HIDDEN: i32 = 1;
    pub const DOTA_ABILITY_BEHAVIOR_IGNORE_BACKSWING: i32 = 134217728;
    pub const DOTA_ABILITY_BEHAVIOR_IGNORE_CHANNEL: i32 = 4194304;
    pub const DOTA_ABILITY_BEHAVIOR_IGNORE_INVISIBLE: i32 = 0;
    pub const DOTA_ABILITY_BEHAVIOR_IGNORE_MUTED: i32 = 0;
    pub const DOTA_ABILITY_BEHAVIOR_IGNORE_PSEUDO_QUEUE: i32 = 2097152;
    pub const DOTA_ABILITY_BEHAVIOR_IGNORE_SILENCE: i32 = 0;
    pub const DOTA_ABILITY_BEHAVIOR_IMMEDIATE: i32 = 2048;
    pub const DOTA_ABILITY_BEHAVIOR_INNATE_UI: i32 = 0;
    pub const DOTA_ABILITY_BEHAVIOR_IS_FAKE_ITEM: i32 = 0;
    pub const DOTA_ABILITY_BEHAVIOR_ITEM: i32 = 256;
    pub const DOTA_ABILITY_BEHAVIOR_ITEM_IMBUE: i32 = 0;
    pub const DOTA_ABILITY_BEHAVIOR_LAST_RESORT_POINT: i32 = -2147483648;
    pub const DOTA_ABILITY_BEHAVIOR_NONE: i32 = 0;
    pub const DOTA_ABILITY_BEHAVIOR_NORMAL_WHEN_STOLEN: i32 = 67108864;
    pub const DOTA_ABILITY_BEHAVIOR_NOT_LEARNABLE: i32 = 64;
    pub const DOTA_ABILITY_BEHAVIOR_NO_TARGET: i32 = 4;
    pub const DOTA_ABILITY_BEHAVIOR_OPTIONAL_NO_TARGET: i32 = 32768;
    pub const DOTA_ABILITY_BEHAVIOR_OPTIONAL_POINT: i32 = 16384;
    pub const DOTA_ABILITY_BEHAVIOR_OPTIONAL_UNIT_TARGET: i32 = 8192;
    pub const DOTA_ABILITY_BEHAVIOR_OVERSHOOT: i32 = 0;
    pub const DOTA_ABILITY_BEHAVIOR_PASSIVE: i32 = 2;
    pub const DOTA_ABILITY_BEHAVIOR_POINT: i32 = 16;
    pub const DOTA_ABILITY_BEHAVIOR_ROOT_DISABLES: i32 = 524288;
    pub const DOTA_ABILITY_BEHAVIOR_RUNE_TARGET: i32 = 268435456;
    pub const DOTA_ABILITY_BEHAVIOR_SHOW_IN_GUIDES: i32 = 0;
    pub const DOTA_ABILITY_BEHAVIOR_SKIP_FOR_KEYBINDS: i32 = 0;
    pub const DOTA_ABILITY_BEHAVIOR_SUPPRESS_ASSOCIATED_CONSUMABLE: i32 = 0;
    pub const DOTA_ABILITY_BEHAVIOR_TOGGLE: i32 = 512;
    pub const DOTA_ABILITY_BEHAVIOR_UNIT_TARGET: i32 = 8;
    pub const DOTA_ABILITY_BEHAVIOR_UNLOCKED_BY_EFFECT_INDEX: i32 = 0;
    pub const DOTA_ABILITY_BEHAVIOR_UNRESTRICTED: i32 = 1048576;
    pub const DOTA_ABILITY_BEHAVIOR_UNSWAPPABLE: i32 = 0;
    pub const DOTA_ABILITY_BEHAVIOR_VECTOR_TARGETING: i32 = 1073741824;
    pub const DOTA_HEROPICK_STATE_ALL_DRAFT_SELECT: i32 = 57;
    pub const DOTA_HEROPICK_STATE_AP_SELECT: i32 = 1;
    pub const DOTA_HEROPICK_STATE_AR_SELECT: i32 = 32;
    pub const DOTA_HEROPICK_STATE_BD_SELECT: i32 = 54;
    pub const DOTA_HEROPICK_STATE_CD_BAN1: i32 = 37;
    pub const DOTA_HEROPICK_STATE_CD_BAN2: i32 = 38;
    pub const DOTA_HEROPICK_STATE_CD_BAN3: i32 = 39;
    pub const DOTA_HEROPICK_STATE_CD_BAN4: i32 = 40;
    pub const DOTA_HEROPICK_STATE_CD_BAN5: i32 = 41;
    pub const DOTA_HEROPICK_STATE_CD_BAN6: i32 = 42;
    pub const DOTA_HEROPICK_STATE_CD_CAPTAINPICK: i32 = 36;
    pub const DOTA_HEROPICK_STATE_CD_INTRO: i32 = 35;
    pub const DOTA_HEROPICK_STATE_CD_PICK: i32 = 53;
    pub const DOTA_HEROPICK_STATE_CD_SELECT1: i32 = 43;
    pub const DOTA_HEROPICK_STATE_CD_SELECT10: i32 = 52;
    pub const DOTA_HEROPICK_STATE_CD_SELECT2: i32 = 44;
    pub const DOTA_HEROPICK_STATE_CD_SELECT3: i32 = 45;
    pub const DOTA_HEROPICK_STATE_CD_SELECT4: i32 = 46;
    pub const DOTA_HEROPICK_STATE_CD_SELECT5: i32 = 47;
    pub const DOTA_HEROPICK_STATE_CD_SELECT6: i32 = 48;
    pub const DOTA_HEROPICK_STATE_CD_SELECT7: i32 = 49;
    pub const DOTA_HEROPICK_STATE_CD_SELECT8: i32 = 50;
    pub const DOTA_HEROPICK_STATE_CD_SELECT9: i32 = 51;
    pub const DOTA_HEROPICK_STATE_CM_BAN1: i32 = 7;
    pub const DOTA_HEROPICK_STATE_CM_BAN10: i32 = 16;
    pub const DOTA_HEROPICK_STATE_CM_BAN11: i32 = 17;
    pub const DOTA_HEROPICK_STATE_CM_BAN12: i32 = 18;
    pub const DOTA_HEROPICK_STATE_CM_BAN13: i32 = 19;
    pub const DOTA_HEROPICK_STATE_CM_BAN14: i32 = 20;
    pub const DOTA_HEROPICK_STATE_CM_BAN2: i32 = 8;
    pub const DOTA_HEROPICK_STATE_CM_BAN3: i32 = 9;
    pub const DOTA_HEROPICK_STATE_CM_BAN4: i32 = 10;
    pub const DOTA_HEROPICK_STATE_CM_BAN5: i32 = 11;
    pub const DOTA_HEROPICK_STATE_CM_BAN6: i32 = 12;
    pub const DOTA_HEROPICK_STATE_CM_BAN7: i32 = 13;
    pub const DOTA_HEROPICK_STATE_CM_BAN8: i32 = 14;
    pub const DOTA_HEROPICK_STATE_CM_BAN9: i32 = 15;
    pub const DOTA_HEROPICK_STATE_CM_CAPTAINPICK: i32 = 6;
    pub const DOTA_HEROPICK_STATE_CM_INTRO: i32 = 5;
    pub const DOTA_HEROPICK_STATE_CM_PICK: i32 = 31;
    pub const DOTA_HEROPICK_STATE_CM_SELECT1: i32 = 21;
    pub const DOTA_HEROPICK_STATE_CM_SELECT10: i32 = 30;
    pub const DOTA_HEROPICK_STATE_CM_SELECT2: i32 = 22;
    pub const DOTA_HEROPICK_STATE_CM_SELECT3: i32 = 23;
    pub const DOTA_HEROPICK_STATE_CM_SELECT4: i32 = 24;
    pub const DOTA_HEROPICK_STATE_CM_SELECT5: i32 = 25;
    pub const DOTA_HEROPICK_STATE_CM_SELECT6: i32 = 26;
    pub const DOTA_HEROPICK_STATE_CM_SELECT7: i32 = 27;
    pub const DOTA_HEROPICK_STATE_CM_SELECT8: i32 = 28;
    pub const DOTA_HEROPICK_STATE_CM_SELECT9: i32 = 29;
    pub const DOTA_HEROPICK_STATE_COUNT: i32 = 62;
    pub const DOTA_HEROPICK_STATE_CUSTOM_PICK_RULES: i32 = 60;
    pub const DOTA_HEROPICK_STATE_FH_SELECT: i32 = 34;
    pub const DOTA_HEROPICK_STATE_INTRO_SELECT_UNUSED: i32 = 3;
    pub const DOTA_HEROPICK_STATE_MO_SELECT: i32 = 33;
    pub const DOTA_HEROPICK_STATE_NONE: i32 = 0;
    pub const DOTA_HEROPICK_STATE_RD_SELECT_UNUSED: i32 = 4;
    pub const DOTA_HEROPICK_STATE_SCENARIO_PICK: i32 = 61;
    pub const DOTA_HEROPICK_STATE_SD_SELECT: i32 = 2;
    pub const DOTA_HEROPICK_STATE_SELECT_PENALTY: i32 = 59;
    pub const DOTA_HERO_PICK_STATE_ABILITY_DRAFT_SELECT: i32 = 55;
    pub const DOTA_HERO_PICK_STATE_ARDM_SELECT: i32 = 56;
    pub const DOTA_HERO_PICK_STATE_CUSTOMGAME_SELECT: i32 = 58;
    pub const DOTA_INVALID_ORDER_ABILITY_CANT_ALT_CAST: i32 = 118;
    pub const DOTA_INVALID_ORDER_ABILITY_CANT_AUTO_CAST: i32 = 44;
    pub const DOTA_INVALID_ORDER_ABILITY_CANT_BE_TOGGLED: i32 = 25;
    pub const DOTA_INVALID_ORDER_ABILITY_CANT_BE_UPGRADED: i32 = 12;
    pub const DOTA_INVALID_ORDER_ABILITY_CANT_BE_UPGRADED_AT_MAX: i32 = 83;
    pub const DOTA_INVALID_ORDER_ABILITY_DISABLED_BY_ROOT: i32 = 73;
    pub const DOTA_INVALID_ORDER_ABILITY_DISABLED_BY_TETHER: i32 = 110;
    pub const DOTA_INVALID_ORDER_ABILITY_INACTIVE: i32 = 84;
    pub const DOTA_INVALID_ORDER_ABILITY_IN_COOLDOWN: i32 = 15;
    pub const DOTA_INVALID_ORDER_ABILITY_IS_HIDDEN: i32 = 60;
    pub const DOTA_INVALID_ORDER_ABILITY_NOT_AN_ITEM: i32 = 8;
    pub const DOTA_INVALID_ORDER_ABILITY_NOT_LEARNED: i32 = 16;
    pub const DOTA_INVALID_ORDER_ABILITY_NOT_OWNED_BY_UNIT: i32 = 11;
    pub const DOTA_INVALID_ORDER_ABILITY_NOT_POSITIONED: i32 = 101;
    pub const DOTA_INVALID_ORDER_ABILITY_NOT_TARGETTED: i32 = 102;
    pub const DOTA_INVALID_ORDER_ABILITY_NOT_UNLOCKED: i32 = 111;
    pub const DOTA_INVALID_ORDER_ABILITY_PING_DEAD_ALLY: i32 = 116;
    pub const DOTA_INVALID_ORDER_ABILITY_REQUIRED: i32 = 4;
    pub const DOTA_INVALID_ORDER_ABILITY_REQUIRES_TARGET: i32 = 103;
    pub const DOTA_INVALID_ORDER_BAD_ABILITY_ENTITY: i32 = 2;
    pub const DOTA_INVALID_ORDER_BEYOND_PHYSICAL_ITEM_LIMIT: i32 = 115;
    pub const DOTA_INVALID_ORDER_CANT_ABILITY_PING_BAD_TEAM: i32 = 100;
    pub const DOTA_INVALID_ORDER_CANT_ACCEPT_ATTACK_TARGET: i32 = 54;
    pub const DOTA_INVALID_ORDER_CANT_ATTACK_BUILDINGS: i32 = 121;
    pub const DOTA_INVALID_ORDER_CANT_BUYBACK_CEASELESS_DIRGE: i32 = 120;
    pub const DOTA_INVALID_ORDER_CANT_BUYBACK_DEVILS_BARGAIN: i32 = 98;
    pub const DOTA_INVALID_ORDER_CANT_BUYBACK_DISABLED_BY_GAME_MODE: i32 = 99;
    pub const DOTA_INVALID_ORDER_CANT_BUYBACK_IN_COOLDOWN: i32 = 91;
    pub const DOTA_INVALID_ORDER_CANT_BUYBACK_NOT_ENOUGH_GOLD: i32 = 90;
    pub const DOTA_INVALID_ORDER_CANT_BUYBACK_UNIT_NOT_A_HERO: i32 = 88;
    pub const DOTA_INVALID_ORDER_CANT_BUYBACK_UNIT_NOT_DEAD: i32 = 89;
    pub const DOTA_INVALID_ORDER_CANT_CAST_DRAG_REQUIRED: i32 = 109;
    pub const DOTA_INVALID_ORDER_CANT_CAST_NO_CHARGES: i32 = 55;
    pub const DOTA_INVALID_ORDER_CANT_CAST_ON_ANCIENT: i32 = 50;
    pub const DOTA_INVALID_ORDER_CANT_CAST_ON_ATTACK_IMMUNE: i32 = 32;
    pub const DOTA_INVALID_ORDER_CANT_CAST_ON_BUILDING: i32 = 49;
    pub const DOTA_INVALID_ORDER_CANT_CAST_ON_CONSIDERED_HERO: i32 = 95;
    pub const DOTA_INVALID_ORDER_CANT_CAST_ON_COURIER: i32 = 59;
    pub const DOTA_INVALID_ORDER_CANT_CAST_ON_CREEP: i32 = 56;
    pub const DOTA_INVALID_ORDER_CANT_CAST_ON_DOMINATED: i32 = 79;
    pub const DOTA_INVALID_ORDER_CANT_CAST_ON_ENEMY: i32 = 30;
    pub const DOTA_INVALID_ORDER_CANT_CAST_ON_HERO: i32 = 47;
    pub const DOTA_INVALID_ORDER_CANT_CAST_ON_MECHANICAL: i32 = 53;
    pub const DOTA_INVALID_ORDER_CANT_CAST_ON_OTHER: i32 = 48;
    pub const DOTA_INVALID_ORDER_CANT_CAST_ON_SUMMONED: i32 = 76;
    pub const DOTA_INVALID_ORDER_CANT_CAST_ON_TEAMMATE: i32 = 29;
    pub const DOTA_INVALID_ORDER_CANT_CAST_PASSIVE_ABILITY: i32 = 17;
    pub const DOTA_INVALID_ORDER_CANT_CAST_RIVER_PAINT: i32 = 107;
    pub const DOTA_INVALID_ORDER_CANT_DENY_HEALTH_TOO_HIGH: i32 = 65;
    pub const DOTA_INVALID_ORDER_CANT_DISASSEMBLE_STASH_OUT_OF_RANGE: i32 = 92;
    pub const DOTA_INVALID_ORDER_CANT_DRAG_CHANNELING_ITEM: i32 = 87;
    pub const DOTA_INVALID_ORDER_CANT_EJECT_ITEM_NOT_IN_STASH: i32 = 93;
    pub const DOTA_INVALID_ORDER_CANT_FOUNTAIN_DROP_UNIT_NOT_DEAD: i32 = 112;
    pub const DOTA_INVALID_ORDER_CANT_GIVE_ITEM_TO_ENEMY: i32 = 58;
    pub const DOTA_INVALID_ORDER_CANT_GLYPH: i32 = 86;
    pub const DOTA_INVALID_ORDER_CANT_LOCKCOMBINE_NEUTRAL_ITEMS: i32 = 117;
    pub const DOTA_INVALID_ORDER_CANT_PICK_UP_ITEM: i32 = 68;
    pub const DOTA_INVALID_ORDER_CANT_PURCHASE_DISALLOWED_ITEM: i32 = 78;
    pub const DOTA_INVALID_ORDER_CANT_RADAR: i32 = 104;
    pub const DOTA_INVALID_ORDER_CANT_SELL_ITEM: i32 = 70;
    pub const DOTA_INVALID_ORDER_CANT_SELL_ITEM_WHILE_DEAD: i32 = 71;
    pub const DOTA_INVALID_ORDER_CANT_SELL_NO_SHOP_IN_RANGE: i32 = 69;
    pub const DOTA_INVALID_ORDER_CANT_SHOP_AUTO_BUY_ENABLED: i32 = 96;
    pub const DOTA_INVALID_ORDER_CAST_CUSTOM: i32 = 80;
    pub const DOTA_INVALID_ORDER_COUNT: i32 = 123;
    pub const DOTA_INVALID_ORDER_CUSTOM_SHOP_NOT_IN_RANGE: i32 = 106;
    pub const DOTA_INVALID_ORDER_DEAD_TARGET: i32 = 19;
    pub const DOTA_INVALID_ORDER_GAME_IS_PAUSED: i32 = 94;
    pub const DOTA_INVALID_ORDER_HERO_CANT_BE_DENIED: i32 = 28;
    pub const DOTA_INVALID_ORDER_HOME_SHOP_NOT_IN_RANGE: i32 = 67;
    pub const DOTA_INVALID_ORDER_ITEM_ALREADY_PURCHASED: i32 = 114;
    pub const DOTA_INVALID_ORDER_ITEM_CANNOT_BE_CONSUMED: i32 = 119;
    pub const DOTA_INVALID_ORDER_ITEM_CANT_BE_DROPPED: i32 = 42;
    pub const DOTA_INVALID_ORDER_ITEM_CANT_BE_MOVED_TO_SLOT: i32 = 52;
    pub const DOTA_INVALID_ORDER_ITEM_CANT_BE_MOVED_TO_STASH: i32 = 51;
    pub const DOTA_INVALID_ORDER_ITEM_IN_COOLDOWN: i32 = 61;
    pub const DOTA_INVALID_ORDER_ITEM_NOT_DISASSEMBLABLE: i32 = 81;
    pub const DOTA_INVALID_ORDER_ITEM_NOT_IN_ACTIVE_INVENTORY: i32 = 37;
    pub const DOTA_INVALID_ORDER_ITEM_NOT_IN_INVENTORY: i32 = 34;
    pub const DOTA_INVALID_ORDER_ITEM_NOT_IN_MAIN_INVENTORY: i32 = 85;
    pub const DOTA_INVALID_ORDER_ITEM_NOT_IN_NEUTRAL_ITEM_STASH: i32 = 113;
    pub const DOTA_INVALID_ORDER_ITEM_NOT_IN_UNIT_INVENTORY: i32 = 35;
    pub const DOTA_INVALID_ORDER_ITEM_OUT_OF_STOCK: i32 = 82;
    pub const DOTA_INVALID_ORDER_NOT_CONTROLLABLE_BY_PLAYER: i32 = 0;
    pub const DOTA_INVALID_ORDER_NOT_ENOUGH_GOLD: i32 = 63;
    pub const DOTA_INVALID_ORDER_NOT_ENOUGH_MANA: i32 = 14;
    pub const DOTA_INVALID_ORDER_NO_COURIER: i32 = 105;
    pub const DOTA_INVALID_ORDER_NO_POINTS_FOR_ABILITY_UPGRADE: i32 = 13;
    pub const DOTA_INVALID_ORDER_NPC_TARGET_REQUIRED: i32 = 5;
    pub const DOTA_INVALID_ORDER_ONLY_DELIBERATE_CHANNELING_CANCEL: i32 = 97;
    pub const DOTA_INVALID_ORDER_PHANTOM_TARGET: i32 = 18;
    pub const DOTA_INVALID_ORDER_PHYSICAL_ITEM_TARGET_REQUIRED: i32 = 9;
    pub const DOTA_INVALID_ORDER_PURCHASE_AUTOCOMBINE_RECIPE: i32 = 64;
    pub const DOTA_INVALID_ORDER_PURCHASE_INVALID_ITEM: i32 = 33;
    pub const DOTA_INVALID_ORDER_PURCHASE_LEVEL: i32 = 122;
    pub const DOTA_INVALID_ORDER_RUNE_TARGET_REQUIRED: i32 = 10;
    pub const DOTA_INVALID_ORDER_SECRET_SHOP_NOT_IN_RANGE: i32 = 62;
    pub const DOTA_INVALID_ORDER_SIDE_SHOP_NOT_IN_RANGE: i32 = 66;
    pub const DOTA_INVALID_ORDER_TARGET_ATTACK_IMMUNE: i32 = 23;
    pub const DOTA_INVALID_ORDER_TARGET_CANT_BE_DENIED: i32 = 72;
    pub const DOTA_INVALID_ORDER_TARGET_CANT_BE_SEEN: i32 = 26;
    pub const DOTA_INVALID_ORDER_TARGET_CANT_TAKE_ITEMS: i32 = 57;
    pub const DOTA_INVALID_ORDER_TARGET_ENTITY_INDEX_OUT_OF_RANGE: i32 = 7;
    pub const DOTA_INVALID_ORDER_TARGET_INVISIBLE: i32 = 27;
    pub const DOTA_INVALID_ORDER_TARGET_INVULNERABLE: i32 = 22;
    pub const DOTA_INVALID_ORDER_TARGET_MAGIC_IMMUNE_ALLY: i32 = 77;
    pub const DOTA_INVALID_ORDER_TARGET_MAGIC_IMMUNE_ENEMY: i32 = 21;
    pub const DOTA_INVALID_ORDER_TARGET_POSITION_OFF_MAP: i32 = 45;
    pub const DOTA_INVALID_ORDER_TARGET_TREE_INDEX_NOT_A_TREE: i32 = 6;
    pub const DOTA_INVALID_ORDER_TARGET_TREE_NOT_ACTIVE: i32 = 43;
    pub const DOTA_INVALID_ORDER_TARGET_UNSELECTABLE: i32 = 36;
    pub const DOTA_INVALID_ORDER_UNIT_CANT_ATTACK: i32 = 41;
    pub const DOTA_INVALID_ORDER_UNIT_CANT_MANIPULATE_ITEMS: i32 = 39;
    pub const DOTA_INVALID_ORDER_UNIT_CANT_MOVE: i32 = 31;
    pub const DOTA_INVALID_ORDER_UNIT_CANT_MOVE_TARGET_OUT_OF_RANGE: i32 = 46;
    pub const DOTA_INVALID_ORDER_UNIT_CANT_PICK_UP_RUNES: i32 = 38;
    pub const DOTA_INVALID_ORDER_UNIT_COMMAND_RESTRICTED: i32 = 74;
    pub const DOTA_INVALID_ORDER_UNIT_IS_DEAD: i32 = 20;
    pub const DOTA_INVALID_ORDER_UNIT_IS_ILLUSION: i32 = 40;
    pub const DOTA_INVALID_ORDER_UNIT_IS_NOT_NPC: i32 = 1;
    pub const DOTA_INVALID_ORDER_UNIT_MUTED: i32 = 75;
    pub const DOTA_INVALID_ORDER_UNIT_OBSTRUCTED: i32 = 108;
    pub const DOTA_INVALID_ORDER_UNIT_SILENCED: i32 = 24;
    pub const DOTA_INVALID_ORDER_UNRECOGNIZED_ORDER: i32 = 3;
    pub const DOTA_ORDER_SUCCESS: i32 = -1;
    pub const DOTA_MOTION_CONTROLLER_PRIORITY_HIGH: i32 = 3;
    pub const DOTA_MOTION_CONTROLLER_PRIORITY_HIGHEST: i32 = 4;
    pub const DOTA_MOTION_CONTROLLER_PRIORITY_LOW: i32 = 1;
    pub const DOTA_MOTION_CONTROLLER_PRIORITY_LOWEST: i32 = 0;
    pub const DOTA_MOTION_CONTROLLER_PRIORITY_MEDIUM: i32 = 2;
    pub const DOTA_MOTION_CONTROLLER_PRIORITY_ULTRA: i32 = 5;
    pub const DOTA_RUNE_ARCANE: i32 = 6;
    pub const DOTA_RUNE_BOUNTY: i32 = 5;
    pub const DOTA_RUNE_COUNT: i32 = 10;
    pub const DOTA_RUNE_DOUBLEDAMAGE: i32 = 0;
    pub const DOTA_RUNE_HASTE: i32 = 1;
    pub const DOTA_RUNE_ILLUSION: i32 = 2;
    pub const DOTA_RUNE_INVALID: i32 = -1;
    pub const DOTA_RUNE_INVISIBILITY: i32 = 3;
    pub const DOTA_RUNE_REGENERATION: i32 = 4;
    pub const DOTA_RUNE_SHIELD: i32 = 9;
    pub const DOTA_RUNE_WATER: i32 = 7;
    pub const DOTA_RUNE_XP: i32 = 8;
    pub const DOTA_SHOP_CUSTOM: i32 = 6;
    pub const DOTA_SHOP_GROUND: i32 = 3;
    pub const DOTA_SHOP_HOME: i32 = 0;
    pub const DOTA_SHOP_NEUTRALS: i32 = 7;
    pub const DOTA_SHOP_NONE: i32 = 8;
    pub const DOTA_SHOP_SECRET: i32 = 2;
    pub const DOTA_SHOP_SECRET2: i32 = 5;
    pub const DOTA_SHOP_SIDE: i32 = 1;
    pub const DOTA_SHOP_SIDE2: i32 = 4;
    pub const DOTA_UNIT_TARGET_FLAG_CAN_BE_SEEN: i32 = 384;
    pub const DOTA_UNIT_TARGET_FLAG_CHECK_DISABLE_HELP: i32 = 65536;
    pub const DOTA_UNIT_TARGET_FLAG_DEAD: i32 = 8;
    pub const DOTA_UNIT_TARGET_FLAG_FOW_VISIBLE: i32 = 128;
    pub const DOTA_UNIT_TARGET_FLAG_INVULNERABLE: i32 = 64;
    pub const DOTA_UNIT_TARGET_FLAG_MAGIC_IMMUNE_ENEMIES: i32 = 16;
    pub const DOTA_UNIT_TARGET_FLAG_MANA_ONLY: i32 = 32768;
    pub const DOTA_UNIT_TARGET_FLAG_MELEE_ONLY: i32 = 4;
    pub const DOTA_UNIT_TARGET_FLAG_NONE: i32 = 0;
    pub const DOTA_UNIT_TARGET_FLAG_NOT_ANCIENTS: i32 = 512;
    pub const DOTA_UNIT_TARGET_FLAG_NOT_ATTACK_IMMUNE: i32 = 16384;
    pub const DOTA_UNIT_TARGET_FLAG_NOT_CREEP_HERO: i32 = 131072;
    pub const DOTA_UNIT_TARGET_FLAG_NOT_DOMINATED: i32 = 2048;
    pub const DOTA_UNIT_TARGET_FLAG_NOT_ILLUSIONS: i32 = 8192;
    pub const DOTA_UNIT_TARGET_FLAG_NOT_MAGIC_IMMUNE_ALLIES: i32 = 32;
    pub const DOTA_UNIT_TARGET_FLAG_NOT_NIGHTMARED: i32 = 524288;
    pub const DOTA_UNIT_TARGET_FLAG_NOT_SUMMONED: i32 = 4096;
    pub const DOTA_UNIT_TARGET_FLAG_NO_INVIS: i32 = 256;
    pub const DOTA_UNIT_TARGET_FLAG_OUT_OF_WORLD: i32 = 262144;
    pub const DOTA_UNIT_TARGET_FLAG_PLAYER_CONTROLLED: i32 = 1024;
    pub const DOTA_UNIT_TARGET_FLAG_PREFER_ENEMIES: i32 = 1048576;
    pub const DOTA_UNIT_TARGET_FLAG_RANGED_ONLY: i32 = 2;
    pub const DOTA_UNIT_TARGET_FLAG_RESPECT_OBSTRUCTIONS: i32 = 2097152;
    pub const DOTA_UNIT_TARGET_TEAM_BOTH: i32 = 3;
    pub const DOTA_UNIT_TARGET_TEAM_CUSTOM: i32 = 4;
    pub const DOTA_UNIT_TARGET_TEAM_ENEMY: i32 = 2;
    pub const DOTA_UNIT_TARGET_TEAM_FRIENDLY: i32 = 1;
    pub const DOTA_UNIT_TARGET_TEAM_NONE: i32 = 0;
    pub const DOTA_UNIT_TARGET_ALL: i32 = 55;
    pub const DOTA_UNIT_TARGET_BASIC: i32 = 18;
    pub const DOTA_UNIT_TARGET_BUILDING: i32 = 4;
    pub const DOTA_UNIT_TARGET_COURIER: i32 = 16;
    pub const DOTA_UNIT_TARGET_CREEP: i32 = 2;
    pub const DOTA_UNIT_TARGET_CUSTOM: i32 = 128;
    pub const DOTA_UNIT_TARGET_HERO: i32 = 1;
    pub const DOTA_UNIT_TARGET_HEROES_AND_CREEPS: i32 = 19;
    pub const DOTA_UNIT_TARGET_NONE: i32 = 0;
    pub const DOTA_UNIT_TARGET_OTHER: i32 = 32;
    pub const DOTA_UNIT_TARGET_SELF: i32 = 256;
    pub const DOTA_UNIT_TARGET_TREE: i32 = 64;
    pub const DOTA_PSEUDO_RANDOM_ARMADILLO_HEARTPIERCER: i32 = 65;
    pub const DOTA_PSEUDO_RANDOM_ATOS: i32 = 25;
    pub const DOTA_PSEUDO_RANDOM_AXE_HELIX: i32 = 8;
    pub const DOTA_PSEUDO_RANDOM_AXE_HELIX_ATTACK: i32 = 9;
    pub const DOTA_PSEUDO_RANDOM_BREWMASTER_CINDER_BREW: i32 = 23;
    pub const DOTA_PSEUDO_RANDOM_BREWMASTER_CRIT: i32 = 22;
    pub const DOTA_PSEUDO_RANDOM_CHAOS_CRIT: i32 = 28;
    pub const DOTA_PSEUDO_RANDOM_CHAOS_DOUBLE_CRIT: i32 = 60;
    pub const DOTA_PSEUDO_RANDOM_CHAOS_KNIGHT_HAVOC: i32 = 80;
    pub const DOTA_PSEUDO_RANDOM_CHAOS_KNIGHT_INNATE_REFUND: i32 = 67;
    pub const DOTA_PSEUDO_RANDOM_CHAOS_TRIPLE_CRIT: i32 = 61;
    pub const DOTA_PSEUDO_RANDOM_CM_FREEZING_FIELD: i32 = 31;
    pub const DOTA_PSEUDO_RANDOM_COLD_REBUKE: i32 = 6;
    pub const DOTA_PSEUDO_RANDOM_CUSTOM_GAME_1: i32 = 84;
    pub const DOTA_PSEUDO_RANDOM_CUSTOM_GAME_10: i32 = 93;
    pub const DOTA_PSEUDO_RANDOM_CUSTOM_GAME_11: i32 = 94;
    pub const DOTA_PSEUDO_RANDOM_CUSTOM_GAME_12: i32 = 95;
    pub const DOTA_PSEUDO_RANDOM_CUSTOM_GAME_13: i32 = 96;
    pub const DOTA_PSEUDO_RANDOM_CUSTOM_GAME_14: i32 = 97;
    pub const DOTA_PSEUDO_RANDOM_CUSTOM_GAME_15: i32 = 98;
    pub const DOTA_PSEUDO_RANDOM_CUSTOM_GAME_16: i32 = 99;
    pub const DOTA_PSEUDO_RANDOM_CUSTOM_GAME_2: i32 = 85;
    pub const DOTA_PSEUDO_RANDOM_CUSTOM_GAME_3: i32 = 86;
    pub const DOTA_PSEUDO_RANDOM_CUSTOM_GAME_4: i32 = 87;
    pub const DOTA_PSEUDO_RANDOM_CUSTOM_GAME_5: i32 = 88;
    pub const DOTA_PSEUDO_RANDOM_CUSTOM_GAME_6: i32 = 89;
    pub const DOTA_PSEUDO_RANDOM_CUSTOM_GAME_7: i32 = 90;
    pub const DOTA_PSEUDO_RANDOM_CUSTOM_GAME_8: i32 = 91;
    pub const DOTA_PSEUDO_RANDOM_CUSTOM_GAME_9: i32 = 92;
    pub const DOTA_PSEUDO_RANDOM_CUSTOM_GENERIC: i32 = 83;
    pub const DOTA_PSEUDO_RANDOM_DAZZLE_SCEPTER: i32 = 27;
    pub const DOTA_PSEUDO_RANDOM_DROW_MARKSMANSHIP: i32 = 13;
    pub const DOTA_PSEUDO_RANDOM_FACELESS_BASH: i32 = 18;
    pub const DOTA_PSEUDO_RANDOM_FACELESS_EVADE_ATTACK: i32 = 20;
    pub const DOTA_PSEUDO_RANDOM_FACELESS_EVADE_SPELL: i32 = 19;
    pub const DOTA_PSEUDO_RANDOM_FACELESS_VOID_BACKTRACK: i32 = 21;
    pub const DOTA_PSEUDO_RANDOM_GENERIC_BASHER: i32 = 32;
    pub const DOTA_PSEUDO_RANDOM_GENERIC_EVASION: i32 = 62;
    pub const DOTA_PSEUDO_RANDOM_GENERIC_HEIGHT_MISS: i32 = 63;
    pub const DOTA_PSEUDO_RANDOM_GENERIC_MISS: i32 = 64;
    pub const DOTA_PSEUDO_RANDOM_HOODWINK_REDIRECT: i32 = 78;
    pub const DOTA_PSEUDO_RANDOM_ITEM_ABYSSAL: i32 = 41;
    pub const DOTA_PSEUDO_RANDOM_ITEM_ABYSSAL_BLOCK: i32 = 42;
    pub const DOTA_PSEUDO_RANDOM_ITEM_BASHER: i32 = 37;
    pub const DOTA_PSEUDO_RANDOM_ITEM_BUTTERFLY: i32 = 51;
    pub const DOTA_PSEUDO_RANDOM_ITEM_CRIMSON_GUARD: i32 = 45;
    pub const DOTA_PSEUDO_RANDOM_ITEM_GREATERCRIT: i32 = 35;
    pub const DOTA_PSEUDO_RANDOM_ITEM_HALBRED_MAIM: i32 = 47;
    pub const DOTA_PSEUDO_RANDOM_ITEM_JAVELIN_ACCURACY: i32 = 39;
    pub const DOTA_PSEUDO_RANDOM_ITEM_LESSERCRIT: i32 = 36;
    pub const DOTA_PSEUDO_RANDOM_ITEM_MAELSTROM: i32 = 52;
    pub const DOTA_PSEUDO_RANDOM_ITEM_MJOLLNIR: i32 = 53;
    pub const DOTA_PSEUDO_RANDOM_ITEM_MJOLLNIR_STATIC: i32 = 54;
    pub const DOTA_PSEUDO_RANDOM_ITEM_MKB: i32 = 55;
    pub const DOTA_PSEUDO_RANDOM_ITEM_NAGINATA: i32 = 57;
    pub const DOTA_PSEUDO_RANDOM_ITEM_PMS: i32 = 46;
    pub const DOTA_PSEUDO_RANDOM_ITEM_SANGEKAYA_MAIM: i32 = 49;
    pub const DOTA_PSEUDO_RANDOM_ITEM_SANGEYASHA_MAIM: i32 = 48;
    pub const DOTA_PSEUDO_RANDOM_ITEM_SANGE_MAIM: i32 = 50;
    pub const DOTA_PSEUDO_RANDOM_ITEM_SILVER_EDGE: i32 = 56;
    pub const DOTA_PSEUDO_RANDOM_ITEM_SOLAR_CREST: i32 = 38;
    pub const DOTA_PSEUDO_RANDOM_ITEM_STOUT: i32 = 43;
    pub const DOTA_PSEUDO_RANDOM_ITEM_TRIDENT: i32 = 40;
    pub const DOTA_PSEUDO_RANDOM_ITEM_VANGUARD: i32 = 44;
    pub const DOTA_PSEUDO_RANDOM_JUGG_CRIT: i32 = 26;
    pub const DOTA_PSEUDO_RANDOM_KEZ_SAI: i32 = 79;
    pub const DOTA_PSEUDO_RANDOM_LARGO_FROGSTOMP: i32 = 81;
    pub const DOTA_PSEUDO_RANDOM_LEGION_MOMENT: i32 = 10;
    pub const DOTA_PSEUDO_RANDOM_LONE_DRUID_ENTANGLE: i32 = 17;
    pub const DOTA_PSEUDO_RANDOM_LYCAN_CRIT: i32 = 29;
    pub const DOTA_PSEUDO_RANDOM_MAGNUS_SHARD: i32 = 1;
    pub const DOTA_PSEUDO_RANDOM_MARS_BULWARK: i32 = 73;
    pub const DOTA_PSEUDO_RANDOM_MARS_SHIELD: i32 = 66;
    pub const DOTA_PSEUDO_RANDOM_MUERTA_GUNSLINGER: i32 = 74;
    pub const DOTA_PSEUDO_RANDOM_NAGA_RIPTIDE: i32 = 82;
    pub const DOTA_PSEUDO_RANDOM_NEUTRAL_DROP_TIER1: i32 = 68;
    pub const DOTA_PSEUDO_RANDOM_NEUTRAL_DROP_TIER2: i32 = 69;
    pub const DOTA_PSEUDO_RANDOM_NEUTRAL_DROP_TIER3: i32 = 70;
    pub const DOTA_PSEUDO_RANDOM_NEUTRAL_DROP_TIER4: i32 = 71;
    pub const DOTA_PSEUDO_RANDOM_NEUTRAL_DROP_TIER5: i32 = 72;
    pub const DOTA_PSEUDO_RANDOM_NONE: i32 = 0;
    pub const DOTA_PSEUDO_RANDOM_OD_ESSENCE: i32 = 12;
    pub const DOTA_PSEUDO_RANDOM_OGRE_ITEM_MULTICAST: i32 = 15;
    pub const DOTA_PSEUDO_RANDOM_OGRE_MAGI_FIREBLAST: i32 = 14;
    pub const DOTA_PSEUDO_RANDOM_PANGOLIER_PARRY: i32 = 77;
    pub const DOTA_PSEUDO_RANDOM_PHANTOMASSASSIN_CRIT: i32 = 2;
    pub const DOTA_PSEUDO_RANDOM_PHANTOMASSASSIN_DAGGER: i32 = 3;
    pub const DOTA_PSEUDO_RANDOM_PHANTOMLANCER_JUXTAPOSE: i32 = 4;
    pub const DOTA_PSEUDO_RANDOM_RIKI_SMOKE_SCREEN: i32 = 59;
    pub const DOTA_PSEUDO_RANDOM_SKELETONKING_CRIT: i32 = 33;
    pub const DOTA_PSEUDO_RANDOM_SKELETONKING_CRIT_MORTAL: i32 = 34;
    pub const DOTA_PSEUDO_RANDOM_SLARDAR_BASH: i32 = 11;
    pub const DOTA_PSEUDO_RANDOM_SNAPFIRE_GLANCING: i32 = 76;
    pub const DOTA_PSEUDO_RANDOM_SNIPER_HEADSHOT: i32 = 24;
    pub const DOTA_PSEUDO_RANDOM_SPIRITBREAKER_GREATERBASH: i32 = 16;
    pub const DOTA_PSEUDO_RANDOM_TINY_CRAGGY: i32 = 5;
    pub const DOTA_PSEUDO_RANDOM_TROLL_BASH: i32 = 58;
    pub const DOTA_PSEUDO_RANDOM_TROLL_FERVOR_SHARD: i32 = 75;
    pub const DOTA_PSEUDO_RANDOM_TUSK_CRIT: i32 = 30;
    pub const DOTA_PSEUDO_RANDOM_WOLF_CRIT: i32 = 7;
    pub const LUA_MODIFIER_INVALID: i32 = 4;
    pub const LUA_MODIFIER_MOTION_BOTH: i32 = 3;
    pub const LUA_MODIFIER_MOTION_HORIZONTAL: i32 = 1;
    pub const LUA_MODIFIER_MOTION_NONE: i32 = 0;
    pub const LUA_MODIFIER_MOTION_VERTICAL: i32 = 2;
    pub const MAX_PATTACH_TYPES: i32 = 16;
    pub const PATTACH_ABSORIGIN: i32 = 0;
    pub const PATTACH_ABSORIGIN_FOLLOW: i32 = 1;
    pub const PATTACH_CENTER_FOLLOW: i32 = 13;
    pub const PATTACH_CUSTOMORIGIN: i32 = 2;
    pub const PATTACH_CUSTOMORIGIN_FOLLOW: i32 = 3;
    pub const PATTACH_CUSTOM_GAME_STATE_1: i32 = 14;
    pub const PATTACH_EYES_FOLLOW: i32 = 6;
    pub const PATTACH_HEALTHBAR: i32 = 15;
    pub const PATTACH_INVALID: i32 = -1;
    pub const PATTACH_MAIN_VIEW: i32 = 11;
    pub const PATTACH_OVERHEAD_FOLLOW: i32 = 7;
    pub const PATTACH_POINT: i32 = 4;
    pub const PATTACH_POINT_FOLLOW: i32 = 5;
    pub const PATTACH_RENDERORIGIN_FOLLOW: i32 = 10;
    pub const PATTACH_ROOTBONE_FOLLOW: i32 = 9;
    pub const PATTACH_WATERWAKE: i32 = 12;
    pub const PATTACH_WORLDORIGIN: i32 = 8;
    pub const UF_FAIL_ANCIENT: i32 = 9;
    pub const UF_FAIL_ATTACK_IMMUNE: i32 = 22;
    pub const UF_FAIL_BUILDING: i32 = 6;
    pub const UF_FAIL_CONSIDERED_HERO: i32 = 4;
    pub const UF_FAIL_COURIER: i32 = 7;
    pub const UF_FAIL_CREEP: i32 = 5;
    pub const UF_FAIL_CUSTOM: i32 = 23;
    pub const UF_FAIL_DEAD: i32 = 15;
    pub const UF_FAIL_DISABLE_HELP: i32 = 25;
    pub const UF_FAIL_DOMINATED: i32 = 12;
    pub const UF_FAIL_ENEMY: i32 = 2;
    pub const UF_FAIL_FRIENDLY: i32 = 1;
    pub const UF_FAIL_HERO: i32 = 3;
    pub const UF_FAIL_ILLUSION: i32 = 10;
    pub const UF_FAIL_INVALID_LOCATION: i32 = 24;
    pub const UF_FAIL_INVISIBLE: i32 = 20;
    pub const UF_FAIL_INVULNERABLE: i32 = 18;
    pub const UF_FAIL_IN_FOW: i32 = 19;
    pub const UF_FAIL_MAGIC_IMMUNE_ALLY: i32 = 16;
    pub const UF_FAIL_MAGIC_IMMUNE_ENEMY: i32 = 17;
    pub const UF_FAIL_MELEE: i32 = 13;
    pub const UF_FAIL_NIGHTMARED: i32 = 27;
    pub const UF_FAIL_NOT_PLAYER_CONTROLLED: i32 = 21;
    pub const UF_FAIL_OBSTRUCTED: i32 = 28;
    pub const UF_FAIL_OTHER: i32 = 8;
    pub const UF_FAIL_OUT_OF_WORLD: i32 = 26;
    pub const UF_FAIL_RANGED: i32 = 14;
    pub const UF_FAIL_SUMMONED: i32 = 11;
    pub const UF_SUCCESS: i32 = 0;
    pub const MODIFIER_EVENT_NEUTRAL_ENHANCEMENT_OPTIONS: i32 = 378;
    pub const MODIFIER_EVENT_NEUTRAL_TRINKET_OPTIONS: i32 = 377;
    pub const MODIFIER_EVENT_ON_ABILITY_END_CHANNEL: i32 = 212;
    pub const MODIFIER_EVENT_ON_ABILITY_EXECUTED: i32 = 209;
    pub const MODIFIER_EVENT_ON_ABILITY_FULLY_CAST: i32 = 210;
    pub const MODIFIER_EVENT_ON_ABILITY_START: i32 = 208;
    pub const MODIFIER_EVENT_ON_ABILITY_SWAPPED: i32 = 393;
    pub const MODIFIER_EVENT_ON_ABILITY_TOGGLED: i32 = 371;
    pub const MODIFIER_EVENT_ON_ASSIST: i32 = 268;
    pub const MODIFIER_EVENT_ON_ATTACK: i32 = 200;
    pub const MODIFIER_EVENT_ON_ATTACKED: i32 = 222;
    pub const MODIFIER_EVENT_ON_ATTACK_ALLIED: i32 = 203;
    pub const MODIFIER_EVENT_ON_ATTACK_CANCELLED: i32 = 282;
    pub const MODIFIER_EVENT_ON_ATTACK_FAIL: i32 = 202;
    pub const MODIFIER_EVENT_ON_ATTACK_FINISHED: i32 = 271;
    pub const MODIFIER_EVENT_ON_ATTACK_LANDED: i32 = 201;
    pub const MODIFIER_EVENT_ON_ATTACK_RECORD: i32 = 198;
    pub const MODIFIER_EVENT_ON_ATTACK_RECORD_DESTROY: i32 = 279;
    pub const MODIFIER_EVENT_ON_ATTACK_START: i32 = 199;
    pub const MODIFIER_EVENT_ON_ATTEMPT_PROJECTILE_DODGE: i32 = 289;
    pub const MODIFIER_EVENT_ON_BREAK_INVISIBILITY: i32 = 211;
    pub const MODIFIER_EVENT_ON_BUILDING_KILLED: i32 = 238;
    pub const MODIFIER_EVENT_ON_CLEAVE_ATTACK_LANDED: i32 = 360;
    pub const MODIFIER_EVENT_ON_CUSTOM1: i32 = 406;
    pub const MODIFIER_EVENT_ON_CUSTOM2: i32 = 407;
    pub const MODIFIER_EVENT_ON_CUSTOM3: i32 = 408;
    pub const MODIFIER_EVENT_ON_DAMAGE_CALCULATED: i32 = 220;
    pub const MODIFIER_EVENT_ON_DAMAGE_HPLOSS: i32 = 317;
    pub const MODIFIER_EVENT_ON_DAMAGE_HP_LOSS_SELF: i32 = 411;
    pub const MODIFIER_EVENT_ON_DAY_STARTED: i32 = 347;
    pub const MODIFIER_EVENT_ON_DEATH: i32 = 223;
    pub const MODIFIER_EVENT_ON_DEATH_COMPLETED: i32 = 224;
    pub const MODIFIER_EVENT_ON_DEATH_PREVENTED: i32 = 216;
    pub const MODIFIER_EVENT_ON_DOMINATED: i32 = 266;
    pub const MODIFIER_EVENT_ON_FORCE_PROC_MAGIC_STICK: i32 = 316;
    pub const MODIFIER_EVENT_ON_FOW_TEAM_CHANGED: i32 = 369;
    pub const MODIFIER_EVENT_ON_HEALTH_GAINED: i32 = 232;
    pub const MODIFIER_EVENT_ON_HEAL_RECEIVED: i32 = 236;
    pub const MODIFIER_EVENT_ON_HERO_BEGIN_DYING: i32 = 340;
    pub const MODIFIER_EVENT_ON_HERO_KILLED: i32 = 235;
    pub const MODIFIER_EVENT_ON_ILLUSION_CREATED: i32 = 400;
    pub const MODIFIER_EVENT_ON_KILL: i32 = 267;
    pub const MODIFIER_EVENT_ON_MAGIC_DAMAGE_CALCULATED: i32 = 221;
    pub const MODIFIER_EVENT_ON_MANA_GAINED: i32 = 233;
    pub const MODIFIER_EVENT_ON_MODEL_CHANGED: i32 = 239;
    pub const MODIFIER_EVENT_ON_MODIFIER_ADDED: i32 = 240;
    pub const MODIFIER_EVENT_ON_MODIFIER_REFRESHED: i32 = 392;
    pub const MODIFIER_EVENT_ON_MODIFIER_REMOVED: i32 = 241;
    pub const MODIFIER_EVENT_ON_MUTE_DAMAGE_ABILITIES: i32 = 329;
    pub const MODIFIER_EVENT_ON_NIGHT_STARTED: i32 = 348;
    pub const MODIFIER_EVENT_ON_ORB_EFFECT: i32 = 218;
    pub const MODIFIER_EVENT_ON_ORDER: i32 = 205;
    pub const MODIFIER_EVENT_ON_ORDER_RECEIVED: i32 = 206;
    pub const MODIFIER_EVENT_ON_PROCESS_CLEAVE: i32 = 219;
    pub const MODIFIER_EVENT_ON_PROCESS_UPGRADE: i32 = 213;
    pub const MODIFIER_EVENT_ON_PROJECTILE_DODGE: i32 = 204;
    pub const MODIFIER_EVENT_ON_PROJECTILE_OBSTRUCTION_HIT: i32 = 280;
    pub const MODIFIER_EVENT_ON_PURE_DAMAGE_CALCULATED: i32 = 376;
    pub const MODIFIER_EVENT_ON_PURGE: i32 = 399;
    pub const MODIFIER_EVENT_ON_REDIRECT_HEALTH_GAIN: i32 = 237;
    pub const MODIFIER_EVENT_ON_REFRESH: i32 = 214;
    pub const MODIFIER_EVENT_ON_RESPAWN: i32 = 225;
    pub const MODIFIER_EVENT_ON_RUNE_SPAWN: i32 = 373;
    pub const MODIFIER_EVENT_ON_SCEPTER_UPGRADE_SELECTED: i32 = 242;
    pub const MODIFIER_EVENT_ON_SET_LOCATION: i32 = 231;
    pub const MODIFIER_EVENT_ON_SHARD_UPGRADE_SELECTED: i32 = 243;
    pub const MODIFIER_EVENT_ON_SPELL_TARGET_READY: i32 = 197;
    pub const MODIFIER_EVENT_ON_SPENT_HEALTH: i32 = 227;
    pub const MODIFIER_EVENT_ON_SPENT_ITEM_CHARGE: i32 = 228;
    pub const MODIFIER_EVENT_ON_SPENT_MANA: i32 = 226;
    pub const MODIFIER_EVENT_ON_STATE_CHANGED: i32 = 217;
    pub const MODIFIER_EVENT_ON_TAKEDAMAGE: i32 = 215;
    pub const MODIFIER_EVENT_ON_TAKEDAMAGE_KILLCREDIT: i32 = 234;
    pub const MODIFIER_EVENT_ON_TAKEDAMAGE_POST_UNAVOIDABLE_BLOCK: i32 = 328;
    pub const MODIFIER_EVENT_ON_TELEPORTED: i32 = 230;
    pub const MODIFIER_EVENT_ON_TELEPORTING: i32 = 229;
    pub const MODIFIER_EVENT_ON_TIER_TOKEN_REROLLED: i32 = 366;
    pub const MODIFIER_EVENT_ON_TREE_CUT_DOWN: i32 = 359;
    pub const MODIFIER_EVENT_ON_TREE_PLANTED: i32 = 410;
    pub const MODIFIER_EVENT_ON_UNIT_MOVED: i32 = 207;
    pub const MODIFIER_EVENT_SPELL_APPLIED_SUCCESSFULLY: i32 = 298;
    pub const MODIFIER_FUNCTION_INVALID: i32 = 65535;
    pub const MODIFIER_FUNCTION_LAST: i32 = 419;
    pub const MODIFIER_PROPERTY_ABILITY_LAYOUT: i32 = 265;
    pub const MODIFIER_PROPERTY_ABILITY_POINTS: i32 = 331;
    pub const MODIFIER_PROPERTY_ABSOLUTE_NO_DAMAGE_MAGICAL: i32 = 168;
    pub const MODIFIER_PROPERTY_ABSOLUTE_NO_DAMAGE_PHYSICAL: i32 = 167;
    pub const MODIFIER_PROPERTY_ABSOLUTE_NO_DAMAGE_PURE: i32 = 169;
    pub const MODIFIER_PROPERTY_ABSORB_SPELL: i32 = 155;
    pub const MODIFIER_PROPERTY_ADDITIONAL_NEUTRAL_ITEM_DROPS: i32 = 355;
    pub const MODIFIER_PROPERTY_ALWAYS_ALLOW_ATTACK: i32 = 180;
    pub const MODIFIER_PROPERTY_ALWAYS_AUTOATTACK_WHILE_HOLD_POSITION: i32 = 191;
    pub const MODIFIER_PROPERTY_ALWAYS_ETHEREAL_ATTACK: i32 = 181;
    pub const MODIFIER_PROPERTY_AOE_BONUS_CONSTANT: i32 = 326;
    pub const MODIFIER_PROPERTY_AOE_BONUS_CONSTANT_STACKING: i32 = 327;
    pub const MODIFIER_PROPERTY_AOE_BONUS_PERCENTAGE: i32 = 309;
    pub const MODIFIER_PROPERTY_ATTACKSPEED_ABSOLUTE_MAX: i32 = 338;
    pub const MODIFIER_PROPERTY_ATTACKSPEED_BASE_OVERRIDE: i32 = 31;
    pub const MODIFIER_PROPERTY_ATTACKSPEED_BONUS_CONSTANT: i32 = 33;
    pub const MODIFIER_PROPERTY_ATTACKSPEED_PERCENTAGE: i32 = 288;
    pub const MODIFIER_PROPERTY_ATTACKSPEED_REDUCTION_PERCENTAGE: i32 = 285;
    pub const MODIFIER_PROPERTY_ATTACK_ANIM_TIME_PERCENTAGE: i32 = 133;
    pub const MODIFIER_PROPERTY_ATTACK_HEIGHT_BONUS: i32 = 352;
    pub const MODIFIER_PROPERTY_ATTACK_POINT_CONSTANT: i32 = 41;
    pub const MODIFIER_PROPERTY_ATTACK_POTENCY: i32 = 413;
    pub const MODIFIER_PROPERTY_ATTACK_RANGE_BASE_OVERRIDE: i32 = 115;
    pub const MODIFIER_PROPERTY_ATTACK_RANGE_BONUS: i32 = 116;
    pub const MODIFIER_PROPERTY_ATTACK_RANGE_BONUS_PERCENTAGE: i32 = 118;
    pub const MODIFIER_PROPERTY_ATTACK_RANGE_BONUS_UNIQUE: i32 = 117;
    pub const MODIFIER_PROPERTY_ATTACK_WHILE_MOVING_TARGET: i32 = 287;
    pub const MODIFIER_PROPERTY_AVOID_ATTACK_PROCS: i32 = 372;
    pub const MODIFIER_PROPERTY_AVOID_DAMAGE: i32 = 72;
    pub const MODIFIER_PROPERTY_AVOID_DAMAGE_AFTER_REDUCTIONS: i32 = 299;
    pub const MODIFIER_PROPERTY_AVOID_SPELL: i32 = 73;
    pub const MODIFIER_PROPERTY_BASEATTACK_BONUSDAMAGE: i32 = 4;
    pub const MODIFIER_PROPERTY_BASEATTACK_POSTBONUS: i32 = 368;
    pub const MODIFIER_PROPERTY_BASEDAMAGEOUTGOING_PERCENTAGE: i32 = 61;
    pub const MODIFIER_PROPERTY_BASEDAMAGEOUTGOING_PERCENTAGE_UNIQUE: i32 = 62;
    pub const MODIFIER_PROPERTY_BASE_ARMOR_PER_AGI_BONUS_PERCENTAGE: i32 = 343;
    pub const MODIFIER_PROPERTY_BASE_ATTACKSPEED_PER_AGI_BONUS_PERCENTAGE: i32 = 344;
    pub const MODIFIER_PROPERTY_BASE_ATTACK_TIME_CONSTANT: i32 = 38;
    pub const MODIFIER_PROPERTY_BASE_ATTACK_TIME_CONSTANT_ADJUST: i32 = 39;
    pub const MODIFIER_PROPERTY_BASE_ATTACK_TIME_PERCENTAGE: i32 = 40;
    pub const MODIFIER_PROPERTY_BASE_HP_REGEN_PER_STR_BONUS_PERCENTAGE: i32 = 342;
    pub const MODIFIER_PROPERTY_BASE_MANA_REGEN: i32 = 89;
    pub const MODIFIER_PROPERTY_BASE_MP_REGEN_PER_INT_BONUS_PERCENTAGE: i32 = 345;
    pub const MODIFIER_PROPERTY_BASE_MRES_PER_INT_BONUS_PERCENTAGE: i32 = 346;
    pub const MODIFIER_PROPERTY_BECOME_AGILITY: i32 = 313;
    pub const MODIFIER_PROPERTY_BECOME_INTELLIGENCE: i32 = 314;
    pub const MODIFIER_PROPERTY_BECOME_STRENGTH: i32 = 312;
    pub const MODIFIER_PROPERTY_BECOME_UNIVERSAL: i32 = 315;
    pub const MODIFIER_PROPERTY_BONUSDAMAGEOUTGOING_PERCENTAGE: i32 = 42;
    pub const MODIFIER_PROPERTY_BONUS_DAY_VISION: i32 = 158;
    pub const MODIFIER_PROPERTY_BONUS_DAY_VISION_PERCENTAGE: i32 = 159;
    pub const MODIFIER_PROPERTY_BONUS_LOTUS_HEAL: i32 = 341;
    pub const MODIFIER_PROPERTY_BONUS_NIGHT_VISION: i32 = 160;
    pub const MODIFIER_PROPERTY_BONUS_NIGHT_VISION_UNIQUE: i32 = 161;
    pub const MODIFIER_PROPERTY_BONUS_UPHILL_MISS_CHANCE: i32 = 336;
    pub const MODIFIER_PROPERTY_BONUS_VISION_PERCENTAGE: i32 = 162;
    pub const MODIFIER_PROPERTY_BOT_ATTACK_SCORE_BONUS: i32 = 284;
    pub const MODIFIER_PROPERTY_BOUNTY_CREEP_MULTIPLIER: i32 = 184;
    pub const MODIFIER_PROPERTY_BOUNTY_OTHER_MULTIPLIER: i32 = 185;
    pub const MODIFIER_PROPERTY_BUFF_AMPLIFICATION: i32 = 196;
    pub const MODIFIER_PROPERTY_BUYBACK_PENALTY_PERCENT: i32 = 332;
    pub const MODIFIER_PROPERTY_CANNOT_BE_MISSED: i32 = 417;
    pub const MODIFIER_PROPERTY_CAN_ATTACK_TREES: i32 = 273;
    pub const MODIFIER_PROPERTY_CASTTIME_CONSTANT: i32 = 132;
    pub const MODIFIER_PROPERTY_CASTTIME_PERCENTAGE: i32 = 131;
    pub const MODIFIER_PROPERTY_CAST_RANGE_BONUS: i32 = 111;
    pub const MODIFIER_PROPERTY_CAST_RANGE_BONUS_PERCENTAGE: i32 = 112;
    pub const MODIFIER_PROPERTY_CAST_RANGE_BONUS_STACKING: i32 = 114;
    pub const MODIFIER_PROPERTY_CAST_RANGE_BONUS_TARGET: i32 = 113;
    pub const MODIFIER_PROPERTY_CHANGE_ABILITY_VALUE: i32 = 262;
    pub const MODIFIER_PROPERTY_CONSUMABLE_USE_SPEED: i32 = 390;
    pub const MODIFIER_PROPERTY_CONVERT_ATTACK_PHYSICAL_TO_PURE: i32 = 195;
    pub const MODIFIER_PROPERTY_CONVERT_EXP_TO_GOLD_PCT: i32 = 143;
    pub const MODIFIER_PROPERTY_CONVERT_MANA_COST_TO_HEALTH_COST: i32 = 258;
    pub const MODIFIER_PROPERTY_COOLDOWN_PERCENTAGE: i32 = 129;
    pub const MODIFIER_PROPERTY_COOLDOWN_PERCENTAGE_ONGOING: i32 = 130;
    pub const MODIFIER_PROPERTY_COOLDOWN_PERCENTAGE_STACKING: i32 = 290;
    pub const MODIFIER_PROPERTY_COOLDOWN_REDUCTION_CONSTANT: i32 = 35;
    pub const MODIFIER_PROPERTY_CREATE_BONUS_ILLUSION_CHANCE: i32 = 349;
    pub const MODIFIER_PROPERTY_CREATE_BONUS_ILLUSION_COUNT: i32 = 350;
    pub const MODIFIER_PROPERTY_CREEP_DENY_PERCENT: i32 = 337;
    pub const MODIFIER_PROPERTY_CRITICAL_STRIKE_BONUS: i32 = 194;
    pub const MODIFIER_PROPERTY_CUSTOM1: i32 = 403;
    pub const MODIFIER_PROPERTY_CUSTOM2: i32 = 404;
    pub const MODIFIER_PROPERTY_CUSTOM3: i32 = 405;
    pub const MODIFIER_PROPERTY_DAMAGEOUTGOING_PERCENTAGE: i32 = 43;
    pub const MODIFIER_PROPERTY_DAMAGEOUTGOING_PERCENTAGE_ILLUSION: i32 = 44;
    pub const MODIFIER_PROPERTY_DAMAGEOUTGOING_PERCENTAGE_ILLUSION_AMPLIFY: i32 = 45;
    pub const MODIFIER_PROPERTY_DAMAGEOUTGOING_PERCENTAGE_MULTIPLICATIVE: i32 = 304;
    pub const MODIFIER_PROPERTY_DEATHGOLDCOST: i32 = 138;
    pub const MODIFIER_PROPERTY_DISABLE_AUTOATTACK: i32 = 157;
    pub const MODIFIER_PROPERTY_DISABLE_HEALING: i32 = 178;
    pub const MODIFIER_PROPERTY_DISABLE_MANA_GAIN: i32 = 179;
    pub const MODIFIER_PROPERTY_DISABLE_TURNING: i32 = 260;
    pub const MODIFIER_PROPERTY_DISASSEMBLE_ANYTHING: i32 = 334;
    pub const MODIFIER_PROPERTY_DODGE_PROJECTILE: i32 = 187;
    pub const MODIFIER_PROPERTY_DONT_GIVE_VISION_OF_ATTACKER: i32 = 277;
    pub const MODIFIER_PROPERTY_EVASION_CONSTANT: i32 = 67;
    pub const MODIFIER_PROPERTY_EXP_RATE_BOOST: i32 = 140;
    pub const MODIFIER_PROPERTY_EXTRA_HEALTH_BONUS: i32 = 99;
    pub const MODIFIER_PROPERTY_EXTRA_HEALTH_PERCENTAGE: i32 = 102;
    pub const MODIFIER_PROPERTY_EXTRA_MANA_BONUS: i32 = 100;
    pub const MODIFIER_PROPERTY_EXTRA_MANA_BONUS_PERCENTAGE: i32 = 101;
    pub const MODIFIER_PROPERTY_EXTRA_MANA_PERCENTAGE: i32 = 103;
    pub const MODIFIER_PROPERTY_EXTRA_STRENGTH_BONUS: i32 = 98;
    pub const MODIFIER_PROPERTY_FAIL_ATTACK: i32 = 300;
    pub const MODIFIER_PROPERTY_FIXED_ATTACK_RATE: i32 = 32;
    pub const MODIFIER_PROPERTY_FIXED_DAY_VISION: i32 = 163;
    pub const MODIFIER_PROPERTY_FIXED_MANA_REGEN: i32 = 335;
    pub const MODIFIER_PROPERTY_FIXED_NIGHT_VISION: i32 = 164;
    pub const MODIFIER_PROPERTY_FORBID_ILLUSIONS: i32 = 381;
    pub const MODIFIER_PROPERTY_FORCE_DRAW_MINIMAP: i32 = 259;
    pub const MODIFIER_PROPERTY_FORCE_MAX_HEALTH: i32 = 324;
    pub const MODIFIER_PROPERTY_FORCE_MAX_MANA: i32 = 325;
    pub const MODIFIER_PROPERTY_FOW_TEAM: i32 = 339;
    pub const MODIFIER_PROPERTY_GOLD_RATE_BOOST: i32 = 141;
    pub const MODIFIER_PROPERTY_HAS_BONUS_NEUTRAL_ITEM_CHOICE: i32 = 321;
    pub const MODIFIER_PROPERTY_HAS_BONUS_NEUTRAL_ITEM_PASSIVE: i32 = 322;
    pub const MODIFIER_PROPERTY_HEALTHBAR_PIPS: i32 = 296;
    pub const MODIFIER_PROPERTY_HEALTHBAR_PIPS_FRAGILE: i32 = 416;
    pub const MODIFIER_PROPERTY_HEALTHCOST_PERCENTAGE: i32 = 136;
    pub const MODIFIER_PROPERTY_HEALTHCOST_PERCENTAGE_STACKING: i32 = 137;
    pub const MODIFIER_PROPERTY_HEALTHCOST_REDUCTION_CONSTANT: i32 = 37;
    pub const MODIFIER_PROPERTY_HEALTH_BONUS: i32 = 96;
    pub const MODIFIER_PROPERTY_HEALTH_DRAIN_CONSTANT: i32 = 414;
    pub const MODIFIER_PROPERTY_HEALTH_DRAIN_PERCENTAGE: i32 = 415;
    pub const MODIFIER_PROPERTY_HEALTH_REGEN_CONSTANT: i32 = 93;
    pub const MODIFIER_PROPERTY_HEALTH_REGEN_PERCENTAGE: i32 = 94;
    pub const MODIFIER_PROPERTY_HEALTH_REGEN_PERCENTAGE_UNIQUE: i32 = 95;
    pub const MODIFIER_PROPERTY_HEAL_AMPLIFY_PERCENTAGE_SOURCE: i32 = 51;
    pub const MODIFIER_PROPERTY_HEAL_AMPLIFY_PERCENTAGE_SOURCE_UNIQUE: i32 = 385;
    pub const MODIFIER_PROPERTY_HEAL_AMPLIFY_PERCENTAGE_TARGET: i32 = 52;
    pub const MODIFIER_PROPERTY_HEROFACET_OVERRIDE: i32 = 358;
    pub const MODIFIER_PROPERTY_HEROLEVELSCALE: i32 = 401;
    pub const MODIFIER_PROPERTY_HERO_KILL_BOUNTY_BONUS: i32 = 412;
    pub const MODIFIER_PROPERTY_HP_REGEN_AMPLIFY_PERCENTAGE: i32 = 53;
    pub const MODIFIER_PROPERTY_HP_REGEN_MULTIPLIER_PRE_AMPLIFICATION: i32 = 357;
    pub const MODIFIER_PROPERTY_IGNORE_ATTACKSPEED_LIMIT: i32 = 34;
    pub const MODIFIER_PROPERTY_IGNORE_CAST_ANGLE: i32 = 261;
    pub const MODIFIER_PROPERTY_IGNORE_COOLDOWN: i32 = 272;
    pub const MODIFIER_PROPERTY_IGNORE_FORCE_ATTACK_TARGET: i32 = 409;
    pub const MODIFIER_PROPERTY_IGNORE_MOVESPEED_LIMIT: i32 = 29;
    pub const MODIFIER_PROPERTY_IGNORE_PHYSICAL_ARMOR: i32 = 82;
    pub const MODIFIER_PROPERTY_ILLUSION_LABEL: i32 = 171;
    pub const MODIFIER_PROPERTY_INCOMING_DAMAGE_CONSTANT: i32 = 297;
    pub const MODIFIER_PROPERTY_INCOMING_DAMAGE_CONSTANT_POST: i32 = 303;
    pub const MODIFIER_PROPERTY_INCOMING_DAMAGE_ILLUSION: i32 = 276;
    pub const MODIFIER_PROPERTY_INCOMING_DAMAGE_PERCENTAGE: i32 = 63;
    pub const MODIFIER_PROPERTY_INCOMING_PHYSICAL_DAMAGE_CONSTANT: i32 = 65;
    pub const MODIFIER_PROPERTY_INCOMING_PHYSICAL_DAMAGE_PERCENTAGE: i32 = 64;
    pub const MODIFIER_PROPERTY_INCOMING_SPELL_DAMAGE_CONSTANT: i32 = 66;
    pub const MODIFIER_PROPERTY_INNATE_DAMAGE_BLOCK_PCT_OVERRIDE: i32 = 150;
    pub const MODIFIER_PROPERTY_INVENTORY_SLOT_RESTRICTED: i32 = 365;
    pub const MODIFIER_PROPERTY_INVISIBILITY_ATTACK_BEHAVIOR_EXCEPTION: i32 = 14;
    pub const MODIFIER_PROPERTY_INVISIBILITY_LEVEL: i32 = 13;
    pub const MODIFIER_PROPERTY_IS_ILLUSION: i32 = 170;
    pub const MODIFIER_PROPERTY_IS_SCEPTER: i32 = 250;
    pub const MODIFIER_PROPERTY_IS_SHARD: i32 = 251;
    pub const MODIFIER_PROPERTY_ITEM_SELLBACK_COST: i32 = 333;
    pub const MODIFIER_PROPERTY_KILL_ASSIST_GOLD_BOOST: i32 = 142;
    pub const MODIFIER_PROPERTY_KILL_STREAK_BONUS_GOLD_PERCENTAGE: i32 = 356;
    pub const MODIFIER_PROPERTY_KNOCKBACK_AMPLIFICATION_PERCENTAGE: i32 = 295;
    pub const MODIFIER_PROPERTY_LIFESTEAL_AMPLIFY_PERCENTAGE: i32 = 54;
    pub const MODIFIER_PROPERTY_LIFETIME_FRACTION: i32 = 255;
    pub const MODIFIER_PROPERTY_MAGICAL_ARMOR_PIERCING_PERCENTAGE_TARGET: i32 = 193;
    pub const MODIFIER_PROPERTY_MAGICAL_CONSTANT_BLOCK: i32 = 146;
    pub const MODIFIER_PROPERTY_MAGICAL_LIFESTEAL: i32 = 375;
    pub const MODIFIER_PROPERTY_MAGICAL_RESISTANCE_BASE_REDUCTION: i32 = 83;
    pub const MODIFIER_PROPERTY_MAGICAL_RESISTANCE_BONUS: i32 = 85;
    pub const MODIFIER_PROPERTY_MAGICAL_RESISTANCE_BONUS_ILLUSIONS: i32 = 86;
    pub const MODIFIER_PROPERTY_MAGICAL_RESISTANCE_BONUS_UNIQUE: i32 = 87;
    pub const MODIFIER_PROPERTY_MAGICAL_RESISTANCE_DECREPIFY_UNIQUE: i32 = 88;
    pub const MODIFIER_PROPERTY_MAGICAL_RESISTANCE_DIRECT_MODIFICATION: i32 = 84;
    pub const MODIFIER_PROPERTY_MANACOST_OVERRIDE: i32 = 382;
    pub const MODIFIER_PROPERTY_MANACOST_PERCENTAGE: i32 = 134;
    pub const MODIFIER_PROPERTY_MANACOST_PERCENTAGE_STACKING: i32 = 135;
    pub const MODIFIER_PROPERTY_MANACOST_REDUCTION_CONSTANT: i32 = 36;
    pub const MODIFIER_PROPERTY_MANA_BONUS: i32 = 97;
    pub const MODIFIER_PROPERTY_MANA_DRAIN_AMPLIFY_PERCENTAGE: i32 = 59;
    pub const MODIFIER_PROPERTY_MANA_REGEN_CONSTANT: i32 = 90;
    pub const MODIFIER_PROPERTY_MANA_REGEN_CONSTANT_UNIQUE: i32 = 91;
    pub const MODIFIER_PROPERTY_MANA_REGEN_TOTAL_PERCENTAGE: i32 = 92;
    pub const MODIFIER_PROPERTY_MAX_ATTACK_RANGE: i32 = 120;
    pub const MODIFIER_PROPERTY_MAX_HEALTH_CAP: i32 = 418;
    pub const MODIFIER_PROPERTY_MIN_ATTACK_RANGE: i32 = 119;
    pub const MODIFIER_PROPERTY_MIN_ATTRIBUTE_LEVEL: i32 = 361;
    pub const MODIFIER_PROPERTY_MIN_HEALTH: i32 = 165;
    pub const MODIFIER_PROPERTY_MIN_MANA: i32 = 166;
    pub const MODIFIER_PROPERTY_MIN_PHYSICAL_ARMOR: i32 = 81;
    pub const MODIFIER_PROPERTY_MISS_PERCENTAGE: i32 = 74;
    pub const MODIFIER_PROPERTY_MISS_PERCENTAGE_TARGET: i32 = 354;
    pub const MODIFIER_PROPERTY_MODEL_CHANGE: i32 = 245;
    pub const MODIFIER_PROPERTY_MODEL_SCALE: i32 = 246;
    pub const MODIFIER_PROPERTY_MODEL_SCALE_ANIMATE_TIME: i32 = 247;
    pub const MODIFIER_PROPERTY_MODEL_SCALE_CONSTANT: i32 = 249;
    pub const MODIFIER_PROPERTY_MODEL_SCALE_USE_IN_OUT_EASE: i32 = 248;
    pub const MODIFIER_PROPERTY_MOVESPEED_ABSOLUTE: i32 = 26;
    pub const MODIFIER_PROPERTY_MOVESPEED_ABSOLUTE_MAX: i32 = 28;
    pub const MODIFIER_PROPERTY_MOVESPEED_ABSOLUTE_MIN: i32 = 27;
    pub const MODIFIER_PROPERTY_MOVESPEED_BASE_OVERRIDE: i32 = 17;
    pub const MODIFIER_PROPERTY_MOVESPEED_BONUS_CONSTANT: i32 = 16;
    pub const MODIFIER_PROPERTY_MOVESPEED_BONUS_CONSTANT_UNIQUE: i32 = 24;
    pub const MODIFIER_PROPERTY_MOVESPEED_BONUS_CONSTANT_UNIQUE_2: i32 = 25;
    pub const MODIFIER_PROPERTY_MOVESPEED_BONUS_PERCENTAGE: i32 = 20;
    pub const MODIFIER_PROPERTY_MOVESPEED_BONUS_PERCENTAGE_UNIQUE: i32 = 21;
    pub const MODIFIER_PROPERTY_MOVESPEED_BONUS_UNIQUE: i32 = 22;
    pub const MODIFIER_PROPERTY_MOVESPEED_BONUS_UNIQUE_2: i32 = 23;
    pub const MODIFIER_PROPERTY_MOVESPEED_LIMIT: i32 = 30;
    pub const MODIFIER_PROPERTY_MOVESPEED_MAX_BONUS_CONSTANT: i32 = 379;
    pub const MODIFIER_PROPERTY_MOVESPEED_MAX_OVERRIDE: i32 = 19;
    pub const MODIFIER_PROPERTY_MOVESPEED_MIN_OVERRIDE: i32 = 18;
    pub const MODIFIER_PROPERTY_MOVESPEED_POST_MULTIPLIER_BONUS_CONSTANT: i32 = 380;
    pub const MODIFIER_PROPERTY_MOVESPEED_REDUCTION_PERCENTAGE: i32 = 286;
    pub const MODIFIER_PROPERTY_MP_REGEN_AMPLIFY_PERCENTAGE: i32 = 57;
    pub const MODIFIER_PROPERTY_MP_REGEN_AMPLIFY_PERCENTAGE_UNIQUE: i32 = 58;
    pub const MODIFIER_PROPERTY_MP_RESTORE_AMPLIFY_PERCENTAGE: i32 = 60;
    pub const MODIFIER_PROPERTY_NEGATIVE_EVASION_CONSTANT: i32 = 68;
    pub const MODIFIER_PROPERTY_NO_FREE_TP_SCROLL_ON_DEATH: i32 = 320;
    pub const MODIFIER_PROPERTY_OVERRIDE_ABILITY_SPECIAL: i32 = 263;
    pub const MODIFIER_PROPERTY_OVERRIDE_ABILITY_SPECIAL_VALUE: i32 = 264;
    pub const MODIFIER_PROPERTY_OVERRIDE_ANIMATION: i32 = 153;
    pub const MODIFIER_PROPERTY_OVERRIDE_ANIMATION_RATE: i32 = 154;
    pub const MODIFIER_PROPERTY_OVERRIDE_ATTACK_DAMAGE: i32 = 11;
    pub const MODIFIER_PROPERTY_OVERRIDE_ATTACK_MAGICAL: i32 = 182;
    pub const MODIFIER_PROPERTY_OVERRIDE_BASE_DAMAGE: i32 = 395;
    pub const MODIFIER_PROPERTY_OVERRIDE_CREEP_BOUNTY: i32 = 394;
    pub const MODIFIER_PROPERTY_PACK_RAT: i32 = 293;
    pub const MODIFIER_PROPERTY_PERCENTAGE_DEATHGOLDCOST: i32 = 139;
    pub const MODIFIER_PROPERTY_PERSISTENT_INVISIBILITY: i32 = 15;
    pub const MODIFIER_PROPERTY_PHYSICALDAMAGEOUTGOING_PERCENTAGE: i32 = 294;
    pub const MODIFIER_PROPERTY_PHYSICAL_ARMOR_BASE_PERCENTAGE: i32 = 75;
    pub const MODIFIER_PROPERTY_PHYSICAL_ARMOR_BONUS: i32 = 77;
    pub const MODIFIER_PROPERTY_PHYSICAL_ARMOR_BONUS_POST: i32 = 80;
    pub const MODIFIER_PROPERTY_PHYSICAL_ARMOR_BONUS_UNIQUE: i32 = 78;
    pub const MODIFIER_PROPERTY_PHYSICAL_ARMOR_BONUS_UNIQUE_ACTIVE: i32 = 79;
    pub const MODIFIER_PROPERTY_PHYSICAL_ARMOR_PIERCING_PERCENTAGE_TARGET: i32 = 192;
    pub const MODIFIER_PROPERTY_PHYSICAL_ARMOR_TOTAL_PERCENTAGE: i32 = 76;
    pub const MODIFIER_PROPERTY_PHYSICAL_CONSTANT_BLOCK: i32 = 147;
    pub const MODIFIER_PROPERTY_PHYSICAL_CONSTANT_BLOCK_BONUS: i32 = 149;
    pub const MODIFIER_PROPERTY_PHYSICAL_CONSTANT_BLOCK_SPECIAL: i32 = 148;
    pub const MODIFIER_PROPERTY_PHYSICAL_LIFESTEAL: i32 = 374;
    pub const MODIFIER_PROPERTY_PREATTACK_BONUS_DAMAGE: i32 = 0;
    pub const MODIFIER_PROPERTY_PREATTACK_BONUS_DAMAGE_POST_CRIT: i32 = 3;
    pub const MODIFIER_PROPERTY_PREATTACK_BONUS_DAMAGE_PROC: i32 = 2;
    pub const MODIFIER_PROPERTY_PREATTACK_BONUS_DAMAGE_TARGET: i32 = 1;
    pub const MODIFIER_PROPERTY_PREATTACK_CRITICALSTRIKE: i32 = 144;
    pub const MODIFIER_PROPERTY_PREATTACK_DEADLY_BLOW: i32 = 190;
    pub const MODIFIER_PROPERTY_PREATTACK_TARGET_CRITICALSTRIKE: i32 = 145;
    pub const MODIFIER_PROPERTY_PREREDUCE_INCOMING_DAMAGE_MULT: i32 = 301;
    pub const MODIFIER_PROPERTY_PRESERVE_NEUTRAL_ITEM_PASSIVES: i32 = 323;
    pub const MODIFIER_PROPERTY_PRESERVE_PARTICLES_ON_MODEL_CHANGE: i32 = 270;
    pub const MODIFIER_PROPERTY_PRE_ATTACK: i32 = 12;
    pub const MODIFIER_PROPERTY_PRIMARY_STAT_DAMAGE_MULTIPLIER: i32 = 189;
    pub const MODIFIER_PROPERTY_PROCATTACK_BONUS_DAMAGE_MAGICAL: i32 = 7;
    pub const MODIFIER_PROPERTY_PROCATTACK_BONUS_DAMAGE_MAGICAL_TARGET: i32 = 9;
    pub const MODIFIER_PROPERTY_PROCATTACK_BONUS_DAMAGE_PHYSICAL: i32 = 5;
    pub const MODIFIER_PROPERTY_PROCATTACK_BONUS_DAMAGE_PURE: i32 = 8;
    pub const MODIFIER_PROPERTY_PROCATTACK_CONVERT_PHYSICAL_TO_MAGICAL: i32 = 6;
    pub const MODIFIER_PROPERTY_PROCATTACK_FEEDBACK: i32 = 10;
    pub const MODIFIER_PROPERTY_PROJECTILE_NAME: i32 = 123;
    pub const MODIFIER_PROPERTY_PROJECTILE_SPEED: i32 = 310;
    pub const MODIFIER_PROPERTY_PROJECTILE_SPEED_BONUS: i32 = 121;
    pub const MODIFIER_PROPERTY_PROJECTILE_SPEED_BONUS_PERCENTAGE: i32 = 122;
    pub const MODIFIER_PROPERTY_PROJECTILE_SPEED_TARGET: i32 = 311;
    pub const MODIFIER_PROPERTY_PROVIDES_FOW_POSITION: i32 = 256;
    pub const MODIFIER_PROPERTY_PSEUDORANDOM_BONUS: i32 = 351;
    pub const MODIFIER_PROPERTY_RADAR_COOLDOWN_REDUCTION: i32 = 252;
    pub const MODIFIER_PROPERTY_REDIRECT_HEALTH_GAIN: i32 = 386;
    pub const MODIFIER_PROPERTY_REDIRECT_SPELL: i32 = 367;
    pub const MODIFIER_PROPERTY_REFLECT_SPELL: i32 = 156;
    pub const MODIFIER_PROPERTY_REINCARNATION: i32 = 124;
    pub const MODIFIER_PROPERTY_REINCARNATION_SUPPRESS_FX: i32 = 125;
    pub const MODIFIER_PROPERTY_REPLACE_ATTACK: i32 = 402;
    pub const MODIFIER_PROPERTY_REQUIRED_LEVEL: i32 = 391;
    pub const MODIFIER_PROPERTY_RESPAWNTIME: i32 = 126;
    pub const MODIFIER_PROPERTY_RESPAWNTIME_PERCENTAGE: i32 = 127;
    pub const MODIFIER_PROPERTY_RESPAWNTIME_STACKING: i32 = 128;
    pub const MODIFIER_PROPERTY_RESTORATION_AMPLIFICATION: i32 = 383;
    pub const MODIFIER_PROPERTY_RESTORATION_AMPLIFICATION_UNIQUE: i32 = 384;
    pub const MODIFIER_PROPERTY_SHARE_XPRUNE: i32 = 318;
    pub const MODIFIER_PROPERTY_SKIP_ATTACK_REGULATOR: i32 = 353;
    pub const MODIFIER_PROPERTY_SLOW_RESISTANCE_APPLIES_TO_ATTACKS: i32 = 308;
    pub const MODIFIER_PROPERTY_SLOW_RESISTANCE_STACKING: i32 = 307;
    pub const MODIFIER_PROPERTY_SLOW_RESISTANCE_UNIQUE: i32 = 306;
    pub const MODIFIER_PROPERTY_SPELLS_REQUIRE_HP: i32 = 257;
    pub const MODIFIER_PROPERTY_SPELL_AMPLIFY_PERCENTAGE: i32 = 47;
    pub const MODIFIER_PROPERTY_SPELL_AMPLIFY_PERCENTAGE_TARGET: i32 = 50;
    pub const MODIFIER_PROPERTY_SPELL_AMPLIFY_PERCENTAGE_UNIQUE: i32 = 48;
    pub const MODIFIER_PROPERTY_SPELL_AMPLIFY_PERCENTAGE_UNIQUE_2: i32 = 49;
    pub const MODIFIER_PROPERTY_SPELL_LIFESTEAL_AMPLIFY_PERCENTAGE: i32 = 55;
    pub const MODIFIER_PROPERTY_SPELL_LIFESTEAL_AMPLIFY_PERCENTAGE_UNIQUE: i32 = 56;
    pub const MODIFIER_PROPERTY_SPELL_REDIRECT_TARGET: i32 = 291;
    pub const MODIFIER_PROPERTY_STATS_AGILITY_BONUS: i32 = 105;
    pub const MODIFIER_PROPERTY_STATS_AGILITY_BONUS_PERCENTAGE: i32 = 108;
    pub const MODIFIER_PROPERTY_STATS_INTELLECT_BONUS: i32 = 106;
    pub const MODIFIER_PROPERTY_STATS_INTELLECT_BONUS_PERCENTAGE: i32 = 109;
    pub const MODIFIER_PROPERTY_STATS_INTELLECT_NONE: i32 = 110;
    pub const MODIFIER_PROPERTY_STATS_STRENGTH_BONUS: i32 = 104;
    pub const MODIFIER_PROPERTY_STATS_STRENGTH_BONUS_PERCENTAGE: i32 = 107;
    pub const MODIFIER_PROPERTY_STATUS_RESISTANCE: i32 = 69;
    pub const MODIFIER_PROPERTY_STATUS_RESISTANCE_CASTER: i32 = 71;
    pub const MODIFIER_PROPERTY_STATUS_RESISTANCE_STACKING: i32 = 70;
    pub const MODIFIER_PROPERTY_STRONG_ILLUSION: i32 = 172;
    pub const MODIFIER_PROPERTY_SUPER_ILLUSION: i32 = 173;
    pub const MODIFIER_PROPERTY_SUPER_ILLUSION_WITH_ITEMS: i32 = 398;
    pub const MODIFIER_PROPERTY_SUPER_ILLUSION_WITH_ULTIMATE: i32 = 174;
    pub const MODIFIER_PROPERTY_SUPPRESS_ATTACK_PROCS: i32 = 370;
    pub const MODIFIER_PROPERTY_SUPPRESS_CLEAVE: i32 = 283;
    pub const MODIFIER_PROPERTY_SUPPRESS_CRIT: i32 = 330;
    pub const MODIFIER_PROPERTY_SUPPRESS_FULLSCREEN_DEATH_FX: i32 = 302;
    pub const MODIFIER_PROPERTY_SUPPRESS_INCOMING_CRIT: i32 = 387;
    pub const MODIFIER_PROPERTY_SUPPRESS_INVALID_MOVE_ATTACK_ORDERS: i32 = 389;
    pub const MODIFIER_PROPERTY_SUPPRESS_TELEPORT: i32 = 281;
    pub const MODIFIER_PROPERTY_TEMPEST_DOUBLE: i32 = 269;
    pub const MODIFIER_PROPERTY_TICK_GOLD_MULTIPLIER: i32 = 305;
    pub const MODIFIER_PROPERTY_TIER_TOKEN_REROLL: i32 = 362;
    pub const MODIFIER_PROPERTY_TOOLTIP: i32 = 244;
    pub const MODIFIER_PROPERTY_TOOLTIP2: i32 = 278;
    pub const MODIFIER_PROPERTY_TOTALDAMAGEOUTGOING_PERCENTAGE: i32 = 46;
    pub const MODIFIER_PROPERTY_TOTAL_CONSTANT_BLOCK: i32 = 152;
    pub const MODIFIER_PROPERTY_TOTAL_CONSTANT_BLOCK_STACKING: i32 = 364;
    pub const MODIFIER_PROPERTY_TOTAL_CONSTANT_BLOCK_UNAVOIDABLE_PRE_ARMOR: i32 = 151;
    pub const MODIFIER_PROPERTY_TRANSLATE_ACTIVITY_MODIFIERS: i32 = 253;
    pub const MODIFIER_PROPERTY_TRANSLATE_ATTACK_SOUND: i32 = 254;
    pub const MODIFIER_PROPERTY_TRIGGER_COSMETIC_AND_END_ATTACK: i32 = 188;
    pub const MODIFIER_PROPERTY_TURN_RATE_CONSTANT: i32 = 292;
    pub const MODIFIER_PROPERTY_TURN_RATE_OVERRIDE: i32 = 177;
    pub const MODIFIER_PROPERTY_TURN_RATE_PERCENTAGE: i32 = 176;
    pub const MODIFIER_PROPERTY_UNIT_DISALLOW_UPGRADING: i32 = 186;
    pub const MODIFIER_PROPERTY_UNIT_STATS_NEEDS_REFRESH: i32 = 183;
    pub const MODIFIER_PROPERTY_UNTARGETABLE_FROM: i32 = 396;
    pub const MODIFIER_PROPERTY_UNTARGETABLE_TO: i32 = 397;
    pub const MODIFIER_PROPERTY_UPGRADE_NEUTRAL_ARTIFACTS: i32 = 388;
    pub const MODIFIER_PROPERTY_VISION_DEGREES_RESTRICTION: i32 = 363;
    pub const MODIFIER_PROPERTY_VISUAL_Z_DELTA: i32 = 274;
    pub const MODIFIER_PROPERTY_VISUAL_Z_SPEED_BASE_OVERRIDE: i32 = 275;
    pub const MODIFIER_PROPERTY_XP_DURING_DEATH: i32 = 175;
    pub const MODIFIER_PROPERTY_XP_FOUNTAIN_COUNTDOWN_TIME_OVERRIDE: i32 = 319;
    pub const MODIFIER_PRIORITY_HIGH: i32 = 2;
    pub const MODIFIER_PRIORITY_LOW: i32 = 0;
    pub const MODIFIER_PRIORITY_NORMAL: i32 = 1;
    pub const MODIFIER_PRIORITY_SUPER_ULTRA: i32 = 4;
    pub const MODIFIER_PRIORITY_ULTRA: i32 = 3;
    pub const DOTA_BUFF_REMOVE_ALL: i32 = 0;
    pub const DOTA_BUFF_REMOVE_ALLY: i32 = 2;
    pub const DOTA_BUFF_REMOVE_ENEMY: i32 = 1;
    pub const MODIFIER_STATE_ALLOW_PATHING_THROUGH_BASE_BLOCKER: i32 = 57;
    pub const MODIFIER_STATE_ALLOW_PATHING_THROUGH_CLIFFS: i32 = 52;
    pub const MODIFIER_STATE_ALLOW_PATHING_THROUGH_OBSTRUCTIONS: i32 = 55;
    pub const MODIFIER_STATE_ALLOW_PATHING_THROUGH_POWER_COGS: i32 = 53;
    pub const MODIFIER_STATE_ALLOW_PATHING_THROUGH_TREES: i32 = 42;
    pub const MODIFIER_STATE_ATTACKS_ARE_MELEE: i32 = 59;
    pub const MODIFIER_STATE_ATTACK_ALLIES: i32 = 51;
    pub const MODIFIER_STATE_ATTACK_IMMUNE: i32 = 2;
    pub const MODIFIER_STATE_ATTACK_SELF: i32 = 62;
    pub const MODIFIER_STATE_BLIND: i32 = 32;
    pub const MODIFIER_STATE_BLOCK_DISABLED: i32 = 12;
    pub const MODIFIER_STATE_CANNOT_BE_MOTION_CONTROLLED: i32 = 49;
    pub const MODIFIER_STATE_CANNOT_MISS: i32 = 17;
    pub const MODIFIER_STATE_CANNOT_TARGET_BUILDINGS: i32 = 16;
    pub const MODIFIER_STATE_CANNOT_TARGET_ENEMIES: i32 = 15;
    pub const MODIFIER_STATE_CAN_USE_BACKPACK_ITEMS: i32 = 60;
    pub const MODIFIER_STATE_CASTS_IGNORE_CHANNELING: i32 = 61;
    pub const MODIFIER_STATE_COMMAND_RESTRICTED: i32 = 20;
    pub const MODIFIER_STATE_DEBUFF_IMMUNE: i32 = 56;
    pub const MODIFIER_STATE_DISARMED: i32 = 1;
    pub const MODIFIER_STATE_DOMINATED: i32 = 31;
    pub const MODIFIER_STATE_EVADE_DISABLED: i32 = 13;
    pub const MODIFIER_STATE_FAKE_ALLY: i32 = 34;
    pub const MODIFIER_STATE_FEARED: i32 = 47;
    pub const MODIFIER_STATE_FLYING: i32 = 26;
    pub const MODIFIER_STATE_FLYING_FOR_PATHING_PURPOSES_ONLY: i32 = 35;
    pub const MODIFIER_STATE_FORCED_FLYING_VISION: i32 = 50;
    pub const MODIFIER_STATE_FROZEN: i32 = 19;
    pub const MODIFIER_STATE_HEXED: i32 = 6;
    pub const MODIFIER_STATE_IGNORING_MOVE_AND_ATTACK_ORDERS: i32 = 41;
    pub const MODIFIER_STATE_IGNORING_MOVE_ORDERS: i32 = 58;
    pub const MODIFIER_STATE_IGNORING_STOP_ORDERS: i32 = 46;
    pub const MODIFIER_STATE_INVISIBLE: i32 = 7;
    pub const MODIFIER_STATE_INVULNERABLE: i32 = 8;
    pub const MODIFIER_STATE_LAST: i32 = 64;
    pub const MODIFIER_STATE_LOW_ATTACK_PRIORITY: i32 = 22;
    pub const MODIFIER_STATE_MAGIC_IMMUNE: i32 = 9;
    pub const MODIFIER_STATE_MUTED: i32 = 4;
    pub const MODIFIER_STATE_NEUTRALS_DONT_ATTACK: i32 = 63;
    pub const MODIFIER_STATE_NIGHTMARED: i32 = 11;
    pub const MODIFIER_STATE_NOT_ON_MINIMAP: i32 = 21;
    pub const MODIFIER_STATE_NOT_ON_MINIMAP_FOR_ENEMIES: i32 = 43;
    pub const MODIFIER_STATE_NO_HEALTH_BAR: i32 = 23;
    pub const MODIFIER_STATE_NO_HEALTH_BAR_FOR_ENEMIES: i32 = 24;
    pub const MODIFIER_STATE_NO_HEALTH_BAR_FOR_OTHER_PLAYERS: i32 = 25;
    pub const MODIFIER_STATE_NO_TEAM_MOVE_TO: i32 = 28;
    pub const MODIFIER_STATE_NO_TEAM_SELECT: i32 = 29;
    pub const MODIFIER_STATE_NO_UNIT_COLLISION: i32 = 27;
    pub const MODIFIER_STATE_OUT_OF_GAME: i32 = 33;
    pub const MODIFIER_STATE_PASSIVES_DISABLED: i32 = 30;
    pub const MODIFIER_STATE_PROVIDES_VISION: i32 = 10;
    pub const MODIFIER_STATE_ROOTED: i32 = 0;
    pub const MODIFIER_STATE_SILENCED: i32 = 3;
    pub const MODIFIER_STATE_SPECIALLY_DENIABLE: i32 = 18;
    pub const MODIFIER_STATE_SPECIALLY_UNDENIABLE: i32 = 54;
    pub const MODIFIER_STATE_STUNNED: i32 = 5;
    pub const MODIFIER_STATE_TAUNTED: i32 = 48;
    pub const MODIFIER_STATE_TETHERED: i32 = 45;
    pub const MODIFIER_STATE_TRUESIGHT_IMMUNE: i32 = 36;
    pub const MODIFIER_STATE_UNSELECTABLE: i32 = 14;
    pub const MODIFIER_STATE_UNSLOWABLE: i32 = 44;
    pub const MODIFIER_STATE_UNTARGETABLE: i32 = 37;
    pub const MODIFIER_STATE_UNTARGETABLE_ALLIED: i32 = 38;
    pub const MODIFIER_STATE_UNTARGETABLE_ENEMY: i32 = 39;
    pub const MODIFIER_STATE_UNTARGETABLE_SELF: i32 = 40;
}
