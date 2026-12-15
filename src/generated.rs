// Auto-generated from Dota 2 server.dll g_pScriptVM introspection.
// Do not edit by hand.
#![allow(non_snake_case, non_upper_case_globals, dead_code, unused_imports)]

use crate::entity::Entity;
use crate::math::Vec3;

pub mod raw {
    #[link(wasm_import_module = "dota")]
    extern "C" {
        pub fn dota_m_CBaseAnimatingActivity_ActiveSequenceDuration(ent_id: i32) -> f32;
        pub fn dota_m_CBaseAnimatingActivity_GetCycle(ent_id: i32) -> f32;
        pub fn dota_m_CBaseAnimatingActivity_IsSequenceFinished(ent_id: i32) -> i32;
        pub fn dota_m_CBaseAnimatingActivity_ResetSequence(ent_id: i32, pSequenceName_ptr: *const u8, pSequenceName_len: usize);
        pub fn dota_m_CBaseAnimatingActivity_SequenceDuration(ent_id: i32, pSequenceName_ptr: *const u8, pSequenceName_len: usize) -> f32;
        pub fn dota_m_CBaseAnimatingActivity_SetCycle(ent_id: i32, flCycle: f32);
        pub fn dota_m_CBaseAnimatingActivity_SetPoseParameter(ent_id: i32, szName_ptr: *const u8, szName_len: usize, fValue: f32) -> f32;
        pub fn dota_m_CBaseAnimatingActivity_SetSequence(ent_id: i32, pSequenceName_ptr: *const u8, pSequenceName_len: usize);
        pub fn dota_m_CBaseAnimatingActivity_StopAnimation(ent_id: i32);
        pub fn dota_m_CBaseEntity_AddEffects(ent_id: i32, nFlags: i32);
        pub fn dota_m_CBaseEntity_ApplyAbsVelocityImpulse(ent_id: i32, vecImpulse_x: f32, vecImpulse_y: f32, vecImpulse_z: f32);
        pub fn dota_m_CBaseEntity_ApplyLocalAngularVelocityImpulse(ent_id: i32, angImpulse_x: f32, angImpulse_y: f32, angImpulse_z: f32);
        pub fn dota_m_CBaseEntity_Attribute_GetFloatValue(ent_id: i32, pName_ptr: *const u8, pName_len: usize, flDefault: f32) -> f32;
        pub fn dota_m_CBaseEntity_Attribute_GetIntValue(ent_id: i32, pName_ptr: *const u8, pName_len: usize, nDefault: i32) -> i32;
        pub fn dota_m_CBaseEntity_Attribute_SetFloatValue(ent_id: i32, pName_ptr: *const u8, pName_len: usize, flValue: f32);
        pub fn dota_m_CBaseEntity_Attribute_SetIntValue(ent_id: i32, pName_ptr: *const u8, pName_len: usize, nValue: i32);
        pub fn dota_m_CBaseEntity_DeleteAttribute(ent_id: i32, pName_ptr: *const u8, pName_len: usize);
        pub fn dota_m_CBaseEntity_EmitSound(ent_id: i32, soundname_ptr: *const u8, soundname_len: usize);
        pub fn dota_m_CBaseEntity_EmitSoundParams(ent_id: i32, soundname_ptr: *const u8, soundname_len: usize, nPitch: i32, flVolume: f32, flDelay: f32);
        pub fn dota_m_CBaseEntity_EyeAngles(ent_id: i32, out_xyz: *mut f32);
        pub fn dota_m_CBaseEntity_FirstMoveChild(ent_id: i32) -> i32;
        pub fn dota_m_CBaseEntity_FollowEntity(ent_id: i32, hEnt: i32, bBoneMerge: i32);
        pub fn dota_m_CBaseEntity_FollowEntityMerge(ent_id: i32, hEnt: i32, pszBoneOrAttachName_ptr: *const u8, pszBoneOrAttachName_len: usize);
        pub fn dota_m_CBaseEntity_GatherCriteria(ent_id: i32, hResult: i32);
        pub fn dota_m_CBaseEntity_GetAbsScale(ent_id: i32) -> f32;
        pub fn dota_m_CBaseEntity_GetAngles(ent_id: i32, out_xyz: *mut f32);
        pub fn dota_m_CBaseEntity_GetAnglesAsVector(ent_id: i32, out_xyz: *mut f32);
        pub fn dota_m_CBaseEntity_GetAngularVelocity(ent_id: i32, out_xyz: *mut f32);
        pub fn dota_m_CBaseEntity_GetBaseVelocity(ent_id: i32, out_xyz: *mut f32);
        pub fn dota_m_CBaseEntity_GetBoundingMaxs(ent_id: i32, out_xyz: *mut f32);
        pub fn dota_m_CBaseEntity_GetBoundingMins(ent_id: i32, out_xyz: *mut f32);
        pub fn dota_m_CBaseEntity_GetChildren(ent_id: i32) -> i32;
        pub fn dota_m_CBaseEntity_GetForwardVector(ent_id: i32, out_xyz: *mut f32);
        pub fn dota_m_CBaseEntity_GetHealth(ent_id: i32) -> i32;
        pub fn dota_m_CBaseEntity_GetLeftVector(ent_id: i32, out_xyz: *mut f32);
        pub fn dota_m_CBaseEntity_GetLocalAngles(ent_id: i32, out_xyz: *mut f32);
        pub fn dota_m_CBaseEntity_GetLocalAngularVelocity(ent_id: i32, out_xyz: *mut f32);
        pub fn dota_m_CBaseEntity_GetLocalOrigin(ent_id: i32, out_xyz: *mut f32);
        pub fn dota_m_CBaseEntity_GetLocalScale(ent_id: i32) -> f32;
        pub fn dota_m_CBaseEntity_GetLocalVelocity(ent_id: i32, out_xyz: *mut f32);
        pub fn dota_m_CBaseEntity_GetMass(ent_id: i32) -> f32;
        pub fn dota_m_CBaseEntity_GetMaxHealth(ent_id: i32) -> i32;
        pub fn dota_m_CBaseEntity_GetMoveParent(ent_id: i32) -> i32;
        pub fn dota_m_CBaseEntity_GetOwner(ent_id: i32) -> i32;
        pub fn dota_m_CBaseEntity_GetOwnerEntity(ent_id: i32) -> i32;
        pub fn dota_m_CBaseEntity_GetRightVector(ent_id: i32, out_xyz: *mut f32);
        pub fn dota_m_CBaseEntity_GetRootMoveParent(ent_id: i32) -> i32;
        pub fn dota_m_CBaseEntity_GetSoundDuration(ent_id: i32, soundname_ptr: *const u8, soundname_len: usize, actormodel_ptr: *const u8, actormodel_len: usize) -> f32;
        pub fn dota_m_CBaseEntity_GetSpawnGroupHandle(ent_id: i32) -> i32;
        pub fn dota_m_CBaseEntity_GetTeam(ent_id: i32) -> i32;
        pub fn dota_m_CBaseEntity_GetTeamNumber(ent_id: i32) -> i32;
        pub fn dota_m_CBaseEntity_GetUpVector(ent_id: i32, out_xyz: *mut f32);
        pub fn dota_m_CBaseEntity_GetVelocity(ent_id: i32, out_xyz: *mut f32);
        pub fn dota_m_CBaseEntity_HasAttribute(ent_id: i32, pName_ptr: *const u8, pName_len: usize) -> i32;
        pub fn dota_m_CBaseEntity_IsAlive(ent_id: i32) -> i32;
        pub fn dota_m_CBaseEntity_IsDOTANPC(ent_id: i32) -> i32;
        pub fn dota_m_CBaseEntity_IsNPC(ent_id: i32) -> i32;
        pub fn dota_m_CBaseEntity_IsPlayer(ent_id: i32) -> i32;
        pub fn dota_m_CBaseEntity_IsPlayerController(ent_id: i32) -> i32;
        pub fn dota_m_CBaseEntity_IsPlayerPawn(ent_id: i32) -> i32;
        pub fn dota_m_CBaseEntity_Kill(ent_id: i32);
        pub fn dota_m_CBaseEntity_NextMovePeer(ent_id: i32) -> i32;
        pub fn dota_m_CBaseEntity_PrecacheScriptSound(ent_id: i32, soundname_ptr: *const u8, soundname_len: usize);
        pub fn dota_m_CBaseEntity_RemoveEffects(ent_id: i32, nFlags: i32);
        pub fn dota_m_CBaseEntity_SetAbsAngles(ent_id: i32, fPitch: f32, fYaw: f32, fRoll: f32);
        pub fn dota_m_CBaseEntity_SetAbsScale(ent_id: i32, flScale: f32);
        pub fn dota_m_CBaseEntity_SetAngles(ent_id: i32, fPitch: f32, fYaw: f32, fRoll: f32);
        pub fn dota_m_CBaseEntity_SetAngularVelocity(ent_id: i32, pitchVel: f32, yawVel: f32, rollVel: f32);
        pub fn dota_m_CBaseEntity_SetConstraint(ent_id: i32, vPos_x: f32, vPos_y: f32, vPos_z: f32);
        pub fn dota_m_CBaseEntity_SetContext(ent_id: i32, pName_ptr: *const u8, pName_len: usize, pValue_ptr: *const u8, pValue_len: usize, duration: f32);
        pub fn dota_m_CBaseEntity_SetContextNum(ent_id: i32, pName_ptr: *const u8, pName_len: usize, fValue: f32, duration: f32);
        pub fn dota_m_CBaseEntity_SetContextThink(ent_id: i32, pszContextName_ptr: *const u8, pszContextName_len: usize, hThinkFunc: i32, flInterval: f32);
        pub fn dota_m_CBaseEntity_SetEntityName(ent_id: i32, pName_ptr: *const u8, pName_len: usize);
        pub fn dota_m_CBaseEntity_SetForwardVector(ent_id: i32, v_x: f32, v_y: f32, v_z: f32);
        pub fn dota_m_CBaseEntity_SetFriction(ent_id: i32, flFriction: f32);
        pub fn dota_m_CBaseEntity_SetGravity(ent_id: i32, flGravity: f32);
        pub fn dota_m_CBaseEntity_SetHealth(ent_id: i32, nHealth: i32);
        pub fn dota_m_CBaseEntity_SetLocalAngles(ent_id: i32, fPitch: f32, fYaw: f32, fRoll: f32);
        pub fn dota_m_CBaseEntity_SetLocalOrigin(ent_id: i32, origin_x: f32, origin_y: f32, origin_z: f32);
        pub fn dota_m_CBaseEntity_SetLocalScale(ent_id: i32, flScale: f32);
        pub fn dota_m_CBaseEntity_SetMass(ent_id: i32, flMass: f32);
        pub fn dota_m_CBaseEntity_SetMaxHealth(ent_id: i32, amt: i32);
        pub fn dota_m_CBaseEntity_SetOrigin(ent_id: i32, v_x: f32, v_y: f32, v_z: f32);
        pub fn dota_m_CBaseEntity_SetOwner(ent_id: i32, pOwner: i32);
        pub fn dota_m_CBaseEntity_SetParent(ent_id: i32, hParent: i32, pAttachmentname_ptr: *const u8, pAttachmentname_len: usize);
        pub fn dota_m_CBaseEntity_SetTeam(ent_id: i32, iTeamNum: i32);
        pub fn dota_m_CBaseEntity_SetVelocity(ent_id: i32, vecVelocity_x: f32, vecVelocity_y: f32, vecVelocity_z: f32);
        pub fn dota_m_CBaseEntity_StopSound(ent_id: i32, soundname_ptr: *const u8, soundname_len: usize);
        pub fn dota_m_CBaseEntity_TakeDamage(ent_id: i32, hInfo: i32) -> i32;
        pub fn dota_m_CBaseEntity_TransformPointWorldToEntity(ent_id: i32, vPoint_x: f32, vPoint_y: f32, vPoint_z: f32, out_xyz: *mut f32);
        pub fn dota_m_CBaseEntity_Trigger(ent_id: i32);
        pub fn dota_m_CBaseEntity_ValidatePrivateScriptScope(ent_id: i32);
        pub fn dota_m_CBaseModelEntity_GetAttachmentAngles(ent_id: i32, iAttachment: i32, out_xyz: *mut f32);
        pub fn dota_m_CBaseModelEntity_GetAttachmentForward(ent_id: i32, iAttachment: i32, out_xyz: *mut f32);
        pub fn dota_m_CBaseModelEntity_GetMaterialGroupHash(ent_id: i32) -> i32;
        pub fn dota_m_CBaseModelEntity_GetModelScale(ent_id: i32) -> f32;
        pub fn dota_m_CBaseModelEntity_GetRenderAlpha(ent_id: i32) -> i32;
        pub fn dota_m_CBaseModelEntity_GetRenderColor(ent_id: i32, out_xyz: *mut f32);
        pub fn dota_m_CBaseModelEntity_ScriptLookupAttachment(ent_id: i32, pAttachmentName_ptr: *const u8, pAttachmentName_len: usize) -> i32;
        pub fn dota_m_CBaseModelEntity_SetBodygroup(ent_id: i32, nBodyGroup: i32, nChoice: i32);
        pub fn dota_m_CBaseModelEntity_SetBodygroupByName(ent_id: i32, pName_ptr: *const u8, pName_len: usize, iValue: i32);
        pub fn dota_m_CBaseModelEntity_SetMaterialGroup(ent_id: i32, pMaterialGroup_ptr: *const u8, pMaterialGroup_len: usize);
        pub fn dota_m_CBaseModelEntity_SetMaterialGroupHash(ent_id: i32, nHash: i32);
        pub fn dota_m_CBaseModelEntity_SetModel(ent_id: i32, pModelName_ptr: *const u8, pModelName_len: usize);
        pub fn dota_m_CBaseModelEntity_SetModelScale(ent_id: i32, flScale: f32);
        pub fn dota_m_CBaseModelEntity_SetRenderAlpha(ent_id: i32, nAlpha: i32);
        pub fn dota_m_CBaseModelEntity_SetRenderColor(ent_id: i32, r: i32, g: i32, b: i32);
        pub fn dota_m_CBaseModelEntity_SetRenderMode(ent_id: i32, nMode: i32);
        pub fn dota_m_CBaseModelEntity_SetSingleMeshGroup(ent_id: i32, pMeshGroupName_ptr: *const u8, pMeshGroupName_len: usize);
        pub fn dota_m_CBaseModelEntity_SetSize(ent_id: i32, mins_x: f32, mins_y: f32, mins_z: f32, maxs_x: f32, maxs_y: f32, maxs_z: f32);
        pub fn dota_m_CBaseModelEntity_SetSkin(ent_id: i32, iSkin: i32);
        pub fn dota_m_CBasePlayerController_GetPawn(ent_id: i32) -> i32;
        pub fn dota_m_CBasePlayerPawn_GetController(ent_id: i32) -> i32;
        pub fn dota_m_CBasePlayerPawn_GetWeaponCount(ent_id: i32) -> i32;
        pub fn dota_m_CBasePlayerPawn_IsNoclipping(ent_id: i32) -> i32;
        pub fn dota_m_CBaseTrigger_Disable(ent_id: i32);
        pub fn dota_m_CBaseTrigger_Enable(ent_id: i32);
        pub fn dota_m_CBaseTrigger_IsTouching(ent_id: i32, hEnt: i32) -> i32;
        pub fn dota_m_CBodyComponent_AddVelocity(ent_id: i32, arg1_x: f32, arg1_y: f32, arg1_z: f32, arg2_x: f32, arg2_y: f32, arg2_z: f32);
        pub fn dota_m_CBodyComponent_DetachFromParent(ent_id: i32);
        pub fn dota_m_CBodyComponent_IsAttachedToParent(ent_id: i32) -> i32;
        pub fn dota_m_CBodyComponent_SetAngularVelocity(ent_id: i32, arg1_x: f32, arg1_y: f32, arg1_z: f32);
        pub fn dota_m_CBodyComponent_SetVelocity(ent_id: i32, arg1_x: f32, arg1_y: f32, arg1_z: f32);
        pub fn dota_m_CCustomGameEventManager_RegisterListener(ent_id: i32, arg1_ptr: *const u8, arg1_len: usize, arg2: i32) -> i32;
        pub fn dota_m_CCustomGameEventManager_Send_ServerToAllClients(ent_id: i32, string_EventName_ptr: *const u8, string_EventName_len: usize, table_EventData: i32);
        pub fn dota_m_CCustomGameEventManager_Send_ServerToPlayer(ent_id: i32, Entity_Player: i32, string_EventName_ptr: *const u8, string_EventName_len: usize, table_EventData: i32);
        pub fn dota_m_CCustomGameEventManager_Send_ServerToTeam(ent_id: i32, int_TeamNumber: i32, string_EventName_ptr: *const u8, string_EventName_len: usize, table_EventData: i32);
        pub fn dota_m_CCustomGameEventManager_UnregisterListener(ent_id: i32, arg1: i32);
        pub fn dota_m_CCustomNetTableManager_SetTableValue(ent_id: i32, string_TableName_ptr: *const u8, string_TableName_len: usize, string_KeyName_ptr: *const u8, string_KeyName_len: usize, script_table_Value: i32) -> i32;
        pub fn dota_m_CDOTABaseAbility_CastAbility(ent_id: i32) -> i32;
        pub fn dota_m_CDOTABaseAbility_ContinueCasting(ent_id: i32) -> i32;
        pub fn dota_m_CDOTABaseAbility_CreateVisibilityNode(ent_id: i32, vLocation_x: f32, vLocation_y: f32, vLocation_z: f32, fRadius: f32, fDuration: f32);
        pub fn dota_m_CDOTABaseAbility_DecrementModifierRefCount(ent_id: i32);
        pub fn dota_m_CDOTABaseAbility_EnableAbilityChargesOnTalentUpgrade(ent_id: i32, hAbility: i32, pszTalentName_ptr: *const u8, pszTalentName_len: usize);
        pub fn dota_m_CDOTABaseAbility_EndChannel(ent_id: i32, bInterrupted: i32);
        pub fn dota_m_CDOTABaseAbility_EndCooldown(ent_id: i32);
        pub fn dota_m_CDOTABaseAbility_ForceSetFrozenCooldown(ent_id: i32, nValue: i32);
        pub fn dota_m_CDOTABaseAbility_GetAOERadius(ent_id: i32) -> f32;
        pub fn dota_m_CDOTABaseAbility_GetAbilityChargeRestoreTime(ent_id: i32, iLevel: i32) -> f32;
        pub fn dota_m_CDOTABaseAbility_GetAbilityDamage(ent_id: i32) -> i32;
        pub fn dota_m_CDOTABaseAbility_GetAbilityIndex(ent_id: i32) -> i32;
        pub fn dota_m_CDOTABaseAbility_GetAbilityTargetFlags(ent_id: i32) -> i32;
        pub fn dota_m_CDOTABaseAbility_GetAbilityTargetTeam(ent_id: i32) -> i32;
        pub fn dota_m_CDOTABaseAbility_GetAbilityTargetType(ent_id: i32) -> i32;
        pub fn dota_m_CDOTABaseAbility_GetAbilityType(ent_id: i32) -> i32;
        pub fn dota_m_CDOTABaseAbility_GetAltCastState(ent_id: i32) -> i32;
        pub fn dota_m_CDOTABaseAbility_GetAnimationIgnoresModelScale(ent_id: i32) -> i32;
        pub fn dota_m_CDOTABaseAbility_GetAutoCastState(ent_id: i32) -> i32;
        pub fn dota_m_CDOTABaseAbility_GetBackswingTime(ent_id: i32) -> f32;
        pub fn dota_m_CDOTABaseAbility_GetBehavior(ent_id: i32) -> f32;
        pub fn dota_m_CDOTABaseAbility_GetBehaviorInt(ent_id: i32) -> i32;
        pub fn dota_m_CDOTABaseAbility_GetCastPoint(ent_id: i32) -> f32;
        pub fn dota_m_CDOTABaseAbility_GetCastPointModifier(ent_id: i32) -> f32;
        pub fn dota_m_CDOTABaseAbility_GetCastRange(ent_id: i32, vLocation_x: f32, vLocation_y: f32, vLocation_z: f32, hTarget: i32) -> i32;
        pub fn dota_m_CDOTABaseAbility_GetCaster(ent_id: i32) -> i32;
        pub fn dota_m_CDOTABaseAbility_GetChannelStartTime(ent_id: i32) -> f32;
        pub fn dota_m_CDOTABaseAbility_GetChannelTime(ent_id: i32) -> f32;
        pub fn dota_m_CDOTABaseAbility_GetChannelledHealthCostPerSecond(ent_id: i32, iLevel: i32) -> i32;
        pub fn dota_m_CDOTABaseAbility_GetChannelledManaCostPerSecond(ent_id: i32, iLevel: i32) -> i32;
        pub fn dota_m_CDOTABaseAbility_GetCloneSource(ent_id: i32) -> i32;
        pub fn dota_m_CDOTABaseAbility_GetConceptRecipientType(ent_id: i32) -> i32;
        pub fn dota_m_CDOTABaseAbility_GetCooldown(ent_id: i32, iLevel: i32) -> f32;
        pub fn dota_m_CDOTABaseAbility_GetCooldownTime(ent_id: i32) -> f32;
        pub fn dota_m_CDOTABaseAbility_GetCooldownTimeRemaining(ent_id: i32) -> f32;
        pub fn dota_m_CDOTABaseAbility_GetCurrentAbilityCharges(ent_id: i32) -> i32;
        pub fn dota_m_CDOTABaseAbility_GetCursorTarget(ent_id: i32) -> i32;
        pub fn dota_m_CDOTABaseAbility_GetCursorTargetingNothing(ent_id: i32) -> i32;
        pub fn dota_m_CDOTABaseAbility_GetDuration(ent_id: i32) -> f32;
        pub fn dota_m_CDOTABaseAbility_GetEffectiveCastRange(ent_id: i32, vLocation_x: f32, vLocation_y: f32, vLocation_z: f32, hTarget: i32) -> i32;
        pub fn dota_m_CDOTABaseAbility_GetEffectiveCooldown(ent_id: i32, iLevel: i32) -> f32;
        pub fn dota_m_CDOTABaseAbility_GetEffectiveHealthCost(ent_id: i32, iLevel: i32) -> i32;
        pub fn dota_m_CDOTABaseAbility_GetEffectiveManaCost(ent_id: i32, iLevel: i32) -> i32;
        pub fn dota_m_CDOTABaseAbility_GetGoldCost(ent_id: i32, iLevel: i32) -> i32;
        pub fn dota_m_CDOTABaseAbility_GetGoldCostForUpgrade(ent_id: i32, iLevel: i32) -> i32;
        pub fn dota_m_CDOTABaseAbility_GetHealthCost(ent_id: i32, iLevel: i32) -> i32;
        pub fn dota_m_CDOTABaseAbility_GetHeroLevelRequiredToUpgrade(ent_id: i32) -> i32;
        pub fn dota_m_CDOTABaseAbility_GetInitialAbilityCharges(ent_id: i32, iLevel: i32) -> i32;
        pub fn dota_m_CDOTABaseAbility_GetLevel(ent_id: i32) -> i32;
        pub fn dota_m_CDOTABaseAbility_GetManaCost(ent_id: i32, iLevel: i32) -> i32;
        pub fn dota_m_CDOTABaseAbility_GetMaxAbilityCharges(ent_id: i32, iLevel: i32) -> i32;
        pub fn dota_m_CDOTABaseAbility_GetMaxLevel(ent_id: i32) -> i32;
        pub fn dota_m_CDOTABaseAbility_GetModifierValue(ent_id: i32) -> f32;
        pub fn dota_m_CDOTABaseAbility_GetModifierValueBonus(ent_id: i32) -> f32;
        pub fn dota_m_CDOTABaseAbility_GetPlaybackRateOverride(ent_id: i32) -> f32;
        pub fn dota_m_CDOTABaseAbility_GetToggleState(ent_id: i32) -> i32;
        pub fn dota_m_CDOTABaseAbility_GetUpgradeRecommended(ent_id: i32) -> i32;
        pub fn dota_m_CDOTABaseAbility_HeroXPChange(ent_id: i32, flXP: f32) -> i32;
        pub fn dota_m_CDOTABaseAbility_IncrementModifierRefCount(ent_id: i32);
        pub fn dota_m_CDOTABaseAbility_IsActivated(ent_id: i32) -> i32;
        pub fn dota_m_CDOTABaseAbility_IsAttributeBonus(ent_id: i32) -> i32;
        pub fn dota_m_CDOTABaseAbility_IsChanneling(ent_id: i32) -> i32;
        pub fn dota_m_CDOTABaseAbility_IsCooldownReady(ent_id: i32) -> i32;
        pub fn dota_m_CDOTABaseAbility_IsCosmetic(ent_id: i32, hEntity: i32) -> i32;
        pub fn dota_m_CDOTABaseAbility_IsFullyCastable(ent_id: i32) -> i32;
        pub fn dota_m_CDOTABaseAbility_IsHidden(ent_id: i32) -> i32;
        pub fn dota_m_CDOTABaseAbility_IsHiddenAsSecondaryAbility(ent_id: i32) -> i32;
        pub fn dota_m_CDOTABaseAbility_IsHiddenWhenStolen(ent_id: i32) -> i32;
        pub fn dota_m_CDOTABaseAbility_IsInAbilityPhase(ent_id: i32) -> i32;
        pub fn dota_m_CDOTABaseAbility_IsItem(ent_id: i32) -> i32;
        pub fn dota_m_CDOTABaseAbility_IsOwnersGoldEnough(ent_id: i32, nIssuerPlayerID: i32) -> i32;
        pub fn dota_m_CDOTABaseAbility_IsOwnersGoldEnoughForUpgrade(ent_id: i32) -> i32;
        pub fn dota_m_CDOTABaseAbility_IsOwnersManaEnough(ent_id: i32) -> i32;
        pub fn dota_m_CDOTABaseAbility_IsPassive(ent_id: i32) -> i32;
        pub fn dota_m_CDOTABaseAbility_IsRefreshable(ent_id: i32) -> i32;
        pub fn dota_m_CDOTABaseAbility_IsSharedWithTeammates(ent_id: i32) -> i32;
        pub fn dota_m_CDOTABaseAbility_IsStealable(ent_id: i32) -> i32;
        pub fn dota_m_CDOTABaseAbility_IsStolen(ent_id: i32) -> i32;
        pub fn dota_m_CDOTABaseAbility_IsToggle(ent_id: i32) -> i32;
        pub fn dota_m_CDOTABaseAbility_IsTrained(ent_id: i32) -> i32;
        pub fn dota_m_CDOTABaseAbility_MarkAbilityButtonDirty(ent_id: i32);
        pub fn dota_m_CDOTABaseAbility_NumModifiersUsingAbility(ent_id: i32) -> i32;
        pub fn dota_m_CDOTABaseAbility_OnAbilityPhaseInterrupted(ent_id: i32);
        pub fn dota_m_CDOTABaseAbility_OnAbilityPhaseStart(ent_id: i32) -> i32;
        pub fn dota_m_CDOTABaseAbility_OnAbilityPinged(ent_id: i32, nPlayerID: i32, bCtrlHeld: i32);
        pub fn dota_m_CDOTABaseAbility_OnChannelFinish(ent_id: i32, bInterrupted: i32);
        pub fn dota_m_CDOTABaseAbility_OnChannelThink(ent_id: i32, flInterval: f32);
        pub fn dota_m_CDOTABaseAbility_OnHeroCalculateStatBonus(ent_id: i32);
        pub fn dota_m_CDOTABaseAbility_OnHeroLevelUp(ent_id: i32);
        pub fn dota_m_CDOTABaseAbility_OnOwnerDied(ent_id: i32);
        pub fn dota_m_CDOTABaseAbility_OnOwnerSpawned(ent_id: i32);
        pub fn dota_m_CDOTABaseAbility_OnSpellStart(ent_id: i32);
        pub fn dota_m_CDOTABaseAbility_OnToggle(ent_id: i32);
        pub fn dota_m_CDOTABaseAbility_OnUpgrade(ent_id: i32);
        pub fn dota_m_CDOTABaseAbility_PayGoldCost(ent_id: i32);
        pub fn dota_m_CDOTABaseAbility_PayGoldCostForUpgrade(ent_id: i32);
        pub fn dota_m_CDOTABaseAbility_PayHealthCost(ent_id: i32);
        pub fn dota_m_CDOTABaseAbility_PayManaCost(ent_id: i32);
        pub fn dota_m_CDOTABaseAbility_PlaysDefaultAnimWhenStolen(ent_id: i32) -> i32;
        pub fn dota_m_CDOTABaseAbility_ProcsMagicStick(ent_id: i32) -> i32;
        pub fn dota_m_CDOTABaseAbility_RefCountsModifiers(ent_id: i32) -> i32;
        pub fn dota_m_CDOTABaseAbility_RefreshAbilityValues(ent_id: i32);
        pub fn dota_m_CDOTABaseAbility_RefreshCharges(ent_id: i32);
        pub fn dota_m_CDOTABaseAbility_RefreshIntrinsicModifier(ent_id: i32);
        pub fn dota_m_CDOTABaseAbility_RefundHealthCost(ent_id: i32);
        pub fn dota_m_CDOTABaseAbility_RefundManaCost(ent_id: i32);
        pub fn dota_m_CDOTABaseAbility_RequiresFacing(ent_id: i32) -> i32;
        pub fn dota_m_CDOTABaseAbility_ResetToggleOnRespawn(ent_id: i32) -> i32;
        pub fn dota_m_CDOTABaseAbility_SetAbilityIndex(ent_id: i32, iIndex: i32);
        pub fn dota_m_CDOTABaseAbility_SetActivated(ent_id: i32, bActivated: i32);
        pub fn dota_m_CDOTABaseAbility_SetAltCastState(ent_id: i32, bAltCastEnabled: i32);
        pub fn dota_m_CDOTABaseAbility_SetChanneling(ent_id: i32, bChanneling: i32);
        pub fn dota_m_CDOTABaseAbility_SetCurrentAbilityCharges(ent_id: i32, nCharges: i32);
        pub fn dota_m_CDOTABaseAbility_SetFrozenCooldown(ent_id: i32, bFrozenCooldown: i32);
        pub fn dota_m_CDOTABaseAbility_SetHidden(ent_id: i32, bHidden: i32);
        pub fn dota_m_CDOTABaseAbility_SetInAbilityPhase(ent_id: i32, bInAbilityPhase: i32);
        pub fn dota_m_CDOTABaseAbility_SetLevel(ent_id: i32, iLevel: i32);
        pub fn dota_m_CDOTABaseAbility_SetOverrideCastPoint(ent_id: i32, flCastPoint: f32);
        pub fn dota_m_CDOTABaseAbility_SetRefCountsModifiers(ent_id: i32, bRefCounts: i32);
        pub fn dota_m_CDOTABaseAbility_SetStealable(ent_id: i32, bStealable: i32);
        pub fn dota_m_CDOTABaseAbility_SetStolen(ent_id: i32, bStolen: i32);
        pub fn dota_m_CDOTABaseAbility_SetUpgradeRecommended(ent_id: i32, bUpgradeRecommended: i32);
        pub fn dota_m_CDOTABaseAbility_ShouldAltCast(ent_id: i32) -> i32;
        pub fn dota_m_CDOTABaseAbility_ShouldUseResources(ent_id: i32) -> i32;
        pub fn dota_m_CDOTABaseAbility_SpeakAbilityConcept(ent_id: i32, iConcept: i32);
        pub fn dota_m_CDOTABaseAbility_StartCooldown(ent_id: i32, flCooldown: f32);
        pub fn dota_m_CDOTABaseAbility_ToggleAbility(ent_id: i32);
        pub fn dota_m_CDOTABaseAbility_ToggleAltCast(ent_id: i32);
        pub fn dota_m_CDOTABaseAbility_ToggleAutoCast(ent_id: i32);
        pub fn dota_m_CDOTABaseAbility_UpgradeAbility(ent_id: i32, bSupressSpeech: i32);
        pub fn dota_m_CDOTABaseAbility_UseResources(ent_id: i32, bMana: i32, bUseHealth: i32, bGold: i32, bCooldown: i32);
        pub fn dota_m_CDOTABaseGameMode_AddAbilityUpgradeToWhitelist(ent_id: i32, pszAbilityName_ptr: *const u8, pszAbilityName_len: usize);
        pub fn dota_m_CDOTABaseGameMode_AddItemToCustomShop(ent_id: i32, pszItemName_ptr: *const u8, pszItemName_len: usize, pszShopName_ptr: *const u8, pszShopName_len: usize, pszCategory_ptr: *const u8, pszCategory_len: usize);
        pub fn dota_m_CDOTABaseGameMode_AddRealTimeCombatAnalyzerQuery(ent_id: i32, hQueryTable: i32, hPlayer: i32, pszQueryName_ptr: *const u8, pszQueryName_len: usize) -> i32;
        pub fn dota_m_CDOTABaseGameMode_AllocateFowBlockerRegion(ent_id: i32, flMinX: f32, flMinY: f32, flMaxX: f32, flMaxY: f32, flGridSize: f32) -> i32;
        pub fn dota_m_CDOTABaseGameMode_AreWeatherEffectsDisabled(ent_id: i32) -> i32;
        pub fn dota_m_CDOTABaseGameMode_ClearBountyRunePickupFilter(ent_id: i32);
        pub fn dota_m_CDOTABaseGameMode_ClearDamageFilter(ent_id: i32);
        pub fn dota_m_CDOTABaseGameMode_ClearExecuteOrderFilter(ent_id: i32);
        pub fn dota_m_CDOTABaseGameMode_ClearHealingFilter(ent_id: i32);
        pub fn dota_m_CDOTABaseGameMode_ClearItemAddedToInventoryFilter(ent_id: i32);
        pub fn dota_m_CDOTABaseGameMode_ClearModifierGainedFilter(ent_id: i32);
        pub fn dota_m_CDOTABaseGameMode_ClearModifyExperienceFilter(ent_id: i32);
        pub fn dota_m_CDOTABaseGameMode_ClearModifyGoldFilter(ent_id: i32);
        pub fn dota_m_CDOTABaseGameMode_ClearRuneSpawnFilter(ent_id: i32);
        pub fn dota_m_CDOTABaseGameMode_ClearTrackingProjectileFilter(ent_id: i32);
        pub fn dota_m_CDOTABaseGameMode_DisableClumpingBehaviorByDefault(ent_id: i32, bDisabled: i32);
        pub fn dota_m_CDOTABaseGameMode_DisableHudFlip(ent_id: i32, bDisable: i32);
        pub fn dota_m_CDOTABaseGameMode_EnableAbilityUpgradeWhitelist(ent_id: i32, bEnabled: i32);
        pub fn dota_m_CDOTABaseGameMode_GetAlwaysShowPlayerInventory(ent_id: i32) -> i32;
        pub fn dota_m_CDOTABaseGameMode_GetAlwaysShowPlayerNames(ent_id: i32) -> i32;
        pub fn dota_m_CDOTABaseGameMode_GetAnnouncerDisabled(ent_id: i32) -> i32;
        pub fn dota_m_CDOTABaseGameMode_GetAnnouncerGameModeAnnounceDisabled(ent_id: i32) -> i32;
        pub fn dota_m_CDOTABaseGameMode_GetCameraDistanceOverride(ent_id: i32) -> f32;
        pub fn dota_m_CDOTABaseGameMode_GetCustomAttributeDerivedStatValue(ent_id: i32, nDerivedStatType: i32) -> f32;
        pub fn dota_m_CDOTABaseGameMode_GetCustomBackpackCooldownPercent(ent_id: i32) -> f32;
        pub fn dota_m_CDOTABaseGameMode_GetCustomBackpackSwapCooldown(ent_id: i32) -> f32;
        pub fn dota_m_CDOTABaseGameMode_GetCustomBuybackCooldownEnabled(ent_id: i32) -> i32;
        pub fn dota_m_CDOTABaseGameMode_GetCustomBuybackCostEnabled(ent_id: i32) -> i32;
        pub fn dota_m_CDOTABaseGameMode_GetCustomDireScore(ent_id: i32) -> i32;
        pub fn dota_m_CDOTABaseGameMode_GetCustomGlyphCooldown(ent_id: i32) -> f32;
        pub fn dota_m_CDOTABaseGameMode_GetCustomHeroMaxLevel(ent_id: i32) -> i32;
        pub fn dota_m_CDOTABaseGameMode_GetCustomRadiantScore(ent_id: i32) -> i32;
        pub fn dota_m_CDOTABaseGameMode_GetCustomScanCooldown(ent_id: i32) -> f32;
        pub fn dota_m_CDOTABaseGameMode_GetDaynightCycleAdvanceRate(ent_id: i32) -> f32;
        pub fn dota_m_CDOTABaseGameMode_GetEventGameSeed(ent_id: i32) -> i32;
        pub fn dota_m_CDOTABaseGameMode_GetEventWindowStartTime(ent_id: i32) -> i32;
        pub fn dota_m_CDOTABaseGameMode_GetFixedRespawnTime(ent_id: i32) -> f32;
        pub fn dota_m_CDOTABaseGameMode_GetFogOfWarDisabled(ent_id: i32) -> i32;
        pub fn dota_m_CDOTABaseGameMode_GetGoldSoundDisabled(ent_id: i32) -> i32;
        pub fn dota_m_CDOTABaseGameMode_GetHUDVisible(ent_id: i32, iElement: i32) -> i32;
        pub fn dota_m_CDOTABaseGameMode_GetMaximumAttackSpeed(ent_id: i32) -> i32;
        pub fn dota_m_CDOTABaseGameMode_GetMinimumAttackSpeed(ent_id: i32) -> i32;
        pub fn dota_m_CDOTABaseGameMode_GetRecommendedItemsDisabled(ent_id: i32) -> i32;
        pub fn dota_m_CDOTABaseGameMode_GetRespawnTimeScale(ent_id: i32) -> f32;
        pub fn dota_m_CDOTABaseGameMode_GetStashPurchasingDisabled(ent_id: i32) -> i32;
        pub fn dota_m_CDOTABaseGameMode_GetStickyItemDisabled(ent_id: i32) -> i32;
        pub fn dota_m_CDOTABaseGameMode_GetTopBarTeamValuesOverride(ent_id: i32) -> i32;
        pub fn dota_m_CDOTABaseGameMode_GetTopBarTeamValuesVisible(ent_id: i32) -> i32;
        pub fn dota_m_CDOTABaseGameMode_GetTowerBackdoorProtectionEnabled(ent_id: i32) -> i32;
        pub fn dota_m_CDOTABaseGameMode_GetUseCustomHeroLevels(ent_id: i32) -> i32;
        pub fn dota_m_CDOTABaseGameMode_GetWaterRuneLastSpawnTime(ent_id: i32) -> f32;
        pub fn dota_m_CDOTABaseGameMode_IsAbilityUpgradeWhitelisted(ent_id: i32, pszAbilityName_ptr: *const u8, pszAbilityName_len: usize) -> i32;
        pub fn dota_m_CDOTABaseGameMode_IsBuybackEnabled(ent_id: i32) -> i32;
        pub fn dota_m_CDOTABaseGameMode_IsDaynightCycleDisabled(ent_id: i32) -> i32;
        pub fn dota_m_CDOTABaseGameMode_IsMinimapFogOfWarDisabled(ent_id: i32) -> i32;
        pub fn dota_m_CDOTABaseGameMode_ListenForQueryFailed(ent_id: i32, hFunction: i32, hContext: i32);
        pub fn dota_m_CDOTABaseGameMode_ListenForQueryProgressChanged(ent_id: i32, hFunction: i32, hContext: i32);
        pub fn dota_m_CDOTABaseGameMode_ListenForQuerySucceeded(ent_id: i32, hFunction: i32, hContext: i32);
        pub fn dota_m_CDOTABaseGameMode_RemoveAbilityUpgradeFromWhitelist(ent_id: i32, pszAbilityName_ptr: *const u8, pszAbilityName_len: usize);
        pub fn dota_m_CDOTABaseGameMode_RemoveItemFromCustomShop(ent_id: i32, pszItemName_ptr: *const u8, pszItemName_len: usize, pszShopName_ptr: *const u8, pszShopName_len: usize);
        pub fn dota_m_CDOTABaseGameMode_RemoveRealTimeCombatAnalyzerQuery(ent_id: i32, nQueryID: i32);
        pub fn dota_m_CDOTABaseGameMode_SetAbilityTuningValueFilter(ent_id: i32, hFunction: i32, hContext: i32);
        pub fn dota_m_CDOTABaseGameMode_SetAllowNeutralItemDrops(ent_id: i32, bEnabled: i32);
        pub fn dota_m_CDOTABaseGameMode_SetAlwaysShowPlayerInventory(ent_id: i32, bAlwaysShow: i32);
        pub fn dota_m_CDOTABaseGameMode_SetAlwaysShowPlayerNames(ent_id: i32, bEnabled: i32);
        pub fn dota_m_CDOTABaseGameMode_SetAnnouncerDisabled(ent_id: i32, bDisabled: i32);
        pub fn dota_m_CDOTABaseGameMode_SetAnnouncerGameModeAnnounceDisabled(ent_id: i32, bDisabled: i32);
        pub fn dota_m_CDOTABaseGameMode_SetBotThinkingEnabled(ent_id: i32, bEnabled: i32);
        pub fn dota_m_CDOTABaseGameMode_SetBotsAlwaysPushWithHuman(ent_id: i32, bAlwaysPush: i32);
        pub fn dota_m_CDOTABaseGameMode_SetBotsInLateGame(ent_id: i32, bLateGame: i32);
        pub fn dota_m_CDOTABaseGameMode_SetBotsMaxPushTier(ent_id: i32, nMaxTier: i32);
        pub fn dota_m_CDOTABaseGameMode_SetBountyRunePickupFilter(ent_id: i32, hFunction: i32, hContext: i32);
        pub fn dota_m_CDOTABaseGameMode_SetBountyRuneSpawnInterval(ent_id: i32, flInterval: f32);
        pub fn dota_m_CDOTABaseGameMode_SetBuybackEnabled(ent_id: i32, bEnabled: i32);
        pub fn dota_m_CDOTABaseGameMode_SetCameraDistanceOverride(ent_id: i32, flCameraDistanceOverride: f32);
        pub fn dota_m_CDOTABaseGameMode_SetCameraSmoothCountOverride(ent_id: i32, nSmoothCount: i32);
        pub fn dota_m_CDOTABaseGameMode_SetCameraZRange(ent_id: i32, flMinZ: f32, flMaxZ: f32);
        pub fn dota_m_CDOTABaseGameMode_SetCanSellAnywhere(ent_id: i32, bAllow: i32);
        pub fn dota_m_CDOTABaseGameMode_SetCustomAttributeDerivedStatValue(ent_id: i32, nStatType: i32, flNewValue: f32);
        pub fn dota_m_CDOTABaseGameMode_SetCustomBackpackCooldownPercent(ent_id: i32, flPercent: f32);
        pub fn dota_m_CDOTABaseGameMode_SetCustomBackpackSwapCooldown(ent_id: i32, flCooldown: f32);
        pub fn dota_m_CDOTABaseGameMode_SetCustomBuybackCooldownEnabled(ent_id: i32, bEnabled: i32);
        pub fn dota_m_CDOTABaseGameMode_SetCustomBuybackCostEnabled(ent_id: i32, bEnabled: i32);
        pub fn dota_m_CDOTABaseGameMode_SetCustomDireScore(ent_id: i32, nScore: i32);
        pub fn dota_m_CDOTABaseGameMode_SetCustomGameForceHero(ent_id: i32, pHeroName_ptr: *const u8, pHeroName_len: usize);
        pub fn dota_m_CDOTABaseGameMode_SetCustomGlyphCooldown(ent_id: i32, flCooldown: f32);
        pub fn dota_m_CDOTABaseGameMode_SetCustomGlyphMaxCharges(ent_id: i32, iMaxCharges: i32);
        pub fn dota_m_CDOTABaseGameMode_SetCustomHeroMaxLevel(ent_id: i32, arg1: i32);
        pub fn dota_m_CDOTABaseGameMode_SetCustomRadiantScore(ent_id: i32, nScore: i32);
        pub fn dota_m_CDOTABaseGameMode_SetCustomScanCooldown(ent_id: i32, flCooldown: f32);
        pub fn dota_m_CDOTABaseGameMode_SetCustomScanMaxCharges(ent_id: i32, iMaxCharges: i32);
        pub fn dota_m_CDOTABaseGameMode_SetCustomTerrainWeatherEffect(ent_id: i32, pszEffectName_ptr: *const u8, pszEffectName_len: usize);
        pub fn dota_m_CDOTABaseGameMode_SetCustomXPRequiredToReachNextLevel(ent_id: i32, hTable: i32);
        pub fn dota_m_CDOTABaseGameMode_SetDamageFilter(ent_id: i32, hFunction: i32, hContext: i32);
        pub fn dota_m_CDOTABaseGameMode_SetDaynightCycleAdvanceRate(ent_id: i32, flRate: f32);
        pub fn dota_m_CDOTABaseGameMode_SetDaynightCycleDisabled(ent_id: i32, bDisable: i32);
        pub fn dota_m_CDOTABaseGameMode_SetDeathOverlayDisabled(ent_id: i32, bDisabled: i32);
        pub fn dota_m_CDOTABaseGameMode_SetDeathTipsDisabled(ent_id: i32, bDisabled: i32);
        pub fn dota_m_CDOTABaseGameMode_SetDefaultStickyItem(ent_id: i32, pItem_ptr: *const u8, pItem_len: usize);
        pub fn dota_m_CDOTABaseGameMode_SetDraftingBanningTimeOverride(ent_id: i32, flValue: f32);
        pub fn dota_m_CDOTABaseGameMode_SetDraftingHeroPickSelectTimeOverride(ent_id: i32, flValue: f32);
        pub fn dota_m_CDOTABaseGameMode_SetExecuteOrderFilter(ent_id: i32, hFunction: i32, hContext: i32);
        pub fn dota_m_CDOTABaseGameMode_SetFixedRespawnTime(ent_id: i32, flFixedRespawnTime: f32);
        pub fn dota_m_CDOTABaseGameMode_SetFogOfWarDisabled(ent_id: i32, bDisabled: i32);
        pub fn dota_m_CDOTABaseGameMode_SetForceRightClickAttackDisabled(ent_id: i32, bDisabled: i32);
        pub fn dota_m_CDOTABaseGameMode_SetForcedHUDSkin(ent_id: i32, pValue_ptr: *const u8, pValue_len: usize);
        pub fn dota_m_CDOTABaseGameMode_SetForcedHeroCapOnReset(ent_id: i32, cap: i32);
        pub fn dota_m_CDOTABaseGameMode_SetFountainConstantManaRegen(ent_id: i32, flConstantManaRegen: f32);
        pub fn dota_m_CDOTABaseGameMode_SetFountainPercentageHealthRegen(ent_id: i32, flPercentageHealthRegen: f32);
        pub fn dota_m_CDOTABaseGameMode_SetFountainPercentageManaRegen(ent_id: i32, flPercentageManaRegen: f32);
        pub fn dota_m_CDOTABaseGameMode_SetFreeCourierModeEnabled(ent_id: i32, bEnabled: i32);
        pub fn dota_m_CDOTABaseGameMode_SetFriendlyBuildingMoveToEnabled(ent_id: i32, bEnabled: i32);
        pub fn dota_m_CDOTABaseGameMode_SetGiveFreeTPOnDeath(ent_id: i32, bGive: i32);
        pub fn dota_m_CDOTABaseGameMode_SetGoldSoundDisabled(ent_id: i32, bDisabled: i32);
        pub fn dota_m_CDOTABaseGameMode_SetHUDVisible(ent_id: i32, iHUDElement: i32, bVisible: i32);
        pub fn dota_m_CDOTABaseGameMode_SetHealingFilter(ent_id: i32, hFunction: i32, hContext: i32);
        pub fn dota_m_CDOTABaseGameMode_SetHudCombatEventsDisabled(ent_id: i32, bDisabled: i32);
        pub fn dota_m_CDOTABaseGameMode_SetInnateMeleeDamageBlockAmount(ent_id: i32, nAmount: i32);
        pub fn dota_m_CDOTABaseGameMode_SetInnateMeleeDamageBlockPerLevelAmount(ent_id: i32, nPerLevelAmount: i32);
        pub fn dota_m_CDOTABaseGameMode_SetInnateMeleeDamageBlockPercent(ent_id: i32, nPercent: i32);
        pub fn dota_m_CDOTABaseGameMode_SetItemAddedToInventoryFilter(ent_id: i32, hFunction: i32, hContext: i32);
        pub fn dota_m_CDOTABaseGameMode_SetKillableTombstones(ent_id: i32, bEnabled: i32);
        pub fn dota_m_CDOTABaseGameMode_SetKillingSpreeAnnouncerDisabled(ent_id: i32, bDisabled: i32);
        pub fn dota_m_CDOTABaseGameMode_SetLoseGoldOnDeath(ent_id: i32, bEnabled: i32);
        pub fn dota_m_CDOTABaseGameMode_SetLuaGameMode(ent_id: i32, hScript: i32);
        pub fn dota_m_CDOTABaseGameMode_SetMaximumAttackSpeed(ent_id: i32, nMaxSpeed: i32);
        pub fn dota_m_CDOTABaseGameMode_SetMinimapFogOfWarDisabled(ent_id: i32, bDisable: i32);
        pub fn dota_m_CDOTABaseGameMode_SetMinimumAttackSpeed(ent_id: i32, nMinSpeed: i32);
        pub fn dota_m_CDOTABaseGameMode_SetModifierGainedFilter(ent_id: i32, hFunction: i32, hContext: i32);
        pub fn dota_m_CDOTABaseGameMode_SetModifyExperienceFilter(ent_id: i32, hFunction: i32, hContext: i32);
        pub fn dota_m_CDOTABaseGameMode_SetModifyGoldFilter(ent_id: i32, hFunction: i32, hContext: i32);
        pub fn dota_m_CDOTABaseGameMode_SetNeutralItemHideUndiscoveredEnabled(ent_id: i32, bEnable: i32);
        pub fn dota_m_CDOTABaseGameMode_SetNeutralStashEnabled(ent_id: i32, bEnable: i32);
        pub fn dota_m_CDOTABaseGameMode_SetNeutralStashTeamViewOnlyEnabled(ent_id: i32, bEnable: i32);
        pub fn dota_m_CDOTABaseGameMode_SetOverrideSelectionEntity(ent_id: i32, hOverrideEntity: i32);
        pub fn dota_m_CDOTABaseGameMode_SetPauseEnabled(ent_id: i32, bEnabled: i32);
        pub fn dota_m_CDOTABaseGameMode_SetPlayerHeroAvailabilityFiltered(ent_id: i32, bFilter: i32);
        pub fn dota_m_CDOTABaseGameMode_SetPowerRuneSpawnInterval(ent_id: i32, flInterval: f32);
        pub fn dota_m_CDOTABaseGameMode_SetRandomHeroBonusItemGrantDisabled(ent_id: i32, bDisabled: i32);
        pub fn dota_m_CDOTABaseGameMode_SetRecommendedItemsDisabled(ent_id: i32, bDisabled: i32);
        pub fn dota_m_CDOTABaseGameMode_SetRemoveIllusionsOnDeath(ent_id: i32, bRemove: i32);
        pub fn dota_m_CDOTABaseGameMode_SetRespawnTimeScale(ent_id: i32, flValue: f32);
        pub fn dota_m_CDOTABaseGameMode_SetRuneEnabled(ent_id: i32, nRune: i32, bEnabled: i32);
        pub fn dota_m_CDOTABaseGameMode_SetRuneSpawnFilter(ent_id: i32, hFunction: i32, hContext: i32);
        pub fn dota_m_CDOTABaseGameMode_SetSelectionGoldPenaltyEnabled(ent_id: i32, bEnabled: i32);
        pub fn dota_m_CDOTABaseGameMode_SetSendToStashEnabled(ent_id: i32, bEnable: i32);
        pub fn dota_m_CDOTABaseGameMode_SetStashPurchasingDisabled(ent_id: i32, bDisabled: i32);
        pub fn dota_m_CDOTABaseGameMode_SetStickyItemDisabled(ent_id: i32, bDisabled: i32);
        pub fn dota_m_CDOTABaseGameMode_SetTPScrollSlotItemOverride(ent_id: i32, pItemName_ptr: *const u8, pItemName_len: usize);
        pub fn dota_m_CDOTABaseGameMode_SetTopBarTeamValue(ent_id: i32, iTeam: i32, nValue: i32);
        pub fn dota_m_CDOTABaseGameMode_SetTopBarTeamValuesOverride(ent_id: i32, bOverride: i32);
        pub fn dota_m_CDOTABaseGameMode_SetTopBarTeamValuesVisible(ent_id: i32, bVisible: i32);
        pub fn dota_m_CDOTABaseGameMode_SetTowerBackdoorProtectionEnabled(ent_id: i32, bEnabled: i32);
        pub fn dota_m_CDOTABaseGameMode_SetTrackingProjectileFilter(ent_id: i32, hFunction: i32, hContext: i32);
        pub fn dota_m_CDOTABaseGameMode_SetUnseenFogOfWarEnabled(ent_id: i32, bEnabled: i32);
        pub fn dota_m_CDOTABaseGameMode_SetUseCustomHeroLevels(ent_id: i32, bEnabled: i32);
        pub fn dota_m_CDOTABaseGameMode_SetUseDefaultDOTARuneSpawnLogic(ent_id: i32, bEnabled: i32);
        pub fn dota_m_CDOTABaseGameMode_SetUseTurboCouriers(ent_id: i32, bEnabled: i32);
        pub fn dota_m_CDOTABaseGameMode_SetWaterRuneLastSpawnTime(ent_id: i32, flValue: f32);
        pub fn dota_m_CDOTABaseGameMode_SetWeatherEffectsDisabled(ent_id: i32, bDisable: i32);
        pub fn dota_m_CDOTABaseGameMode_SetXPRuneSpawnInterval(ent_id: i32, flInterval: f32);
        pub fn dota_m_CDOTABaseGameMode_ShouldGiveFreeTPOnDeath(ent_id: i32) -> i32;
        pub fn dota_m_CDOTAGameManager_GetHeroIDByName(ent_id: i32, arg1_ptr: *const u8, arg1_len: usize) -> i32;
        pub fn dota_m_CDOTAGameRules_AddBotPlayerWithEntityScript(ent_id: i32, arg1_ptr: *const u8, arg1_len: usize, arg2_ptr: *const u8, arg2_len: usize, arg3: i32, arg4_ptr: *const u8, arg4_len: usize, arg5: i32) -> i32;
        pub fn dota_m_CDOTAGameRules_AddEventMetadataLeaderboardEntry(ent_id: i32, arg1_ptr: *const u8, arg1_len: usize, arg2: i32, arg3: i32, arg4: i32, arg5: i32, arg6: i32, arg7: i32, arg8: i32, arg9: i32) -> i32;
        pub fn dota_m_CDOTAGameRules_AddEventMetadataLeaderboardEntryRawScore(ent_id: i32, arg1_ptr: *const u8, arg1_len: usize, arg2: i32, arg3: i32, arg4: i32, arg5: i32, arg6: i32, arg7: i32, arg8: i32) -> i32;
        pub fn dota_m_CDOTAGameRules_AddHeroIDToBlacklist(ent_id: i32, arg1: i32);
        pub fn dota_m_CDOTAGameRules_AddHeroIDToWhitelist(ent_id: i32, arg1: i32);
        pub fn dota_m_CDOTAGameRules_AddHeroToBlacklist(ent_id: i32, arg1_ptr: *const u8, arg1_len: usize);
        pub fn dota_m_CDOTAGameRules_AddHeroToPlayerAvailability(ent_id: i32, arg1: i32, arg2: i32);
        pub fn dota_m_CDOTAGameRules_AddHeroToWhitelist(ent_id: i32, arg1_ptr: *const u8, arg1_len: usize);
        pub fn dota_m_CDOTAGameRules_AddItemToWhiteList(ent_id: i32, arg1_ptr: *const u8, arg1_len: usize);
        pub fn dota_m_CDOTAGameRules_BeginNightstalkerNight(ent_id: i32, arg1: f32);
        pub fn dota_m_CDOTAGameRules_BeginTemporaryNight(ent_id: i32, arg1: f32, arg2: i32);
        pub fn dota_m_CDOTAGameRules_BotPopulate(ent_id: i32);
        pub fn dota_m_CDOTAGameRules_ClearHeroBlacklist(ent_id: i32);
        pub fn dota_m_CDOTAGameRules_ClearHeroWhitelist(ent_id: i32);
        pub fn dota_m_CDOTAGameRules_ClearPlayerHeroAvailability(ent_id: i32, arg1: i32);
        pub fn dota_m_CDOTAGameRules_ClearRiverPaint(ent_id: i32);
        pub fn dota_m_CDOTAGameRules_Defeated(ent_id: i32);
        pub fn dota_m_CDOTAGameRules_DidMatchSignoutTimeOut(ent_id: i32) -> i32;
        pub fn dota_m_CDOTAGameRules_EnableCustomGameSetupAutoLaunch(ent_id: i32, arg1: i32);
        pub fn dota_m_CDOTAGameRules_ExecuteTeamPing(ent_id: i32, arg1: i32, arg2: f32, arg3: f32, arg4: i32, arg5: i32);
        pub fn dota_m_CDOTAGameRules_FinishCustomGameSetup(ent_id: i32);
        pub fn dota_m_CDOTAGameRules_ForceCreepSpawn(ent_id: i32);
        pub fn dota_m_CDOTAGameRules_ForceGameStart(ent_id: i32);
        pub fn dota_m_CDOTAGameRules_GetAnnouncer(ent_id: i32, arg1: i32) -> i32;
        pub fn dota_m_CDOTAGameRules_GetCustomGameDifficulty(ent_id: i32) -> i32;
        pub fn dota_m_CDOTAGameRules_GetCustomGameTeamMaxPlayers(ent_id: i32, arg1: i32) -> i32;
        pub fn dota_m_CDOTAGameRules_GetDOTATime(ent_id: i32, arg1: i32, arg2: i32) -> f32;
        pub fn dota_m_CDOTAGameRules_GetDifficulty(ent_id: i32) -> i32;
        pub fn dota_m_CDOTAGameRules_GetDroppedItem(ent_id: i32, arg1: i32) -> i32;
        pub fn dota_m_CDOTAGameRules_GetGameFrameTime(ent_id: i32) -> f32;
        pub fn dota_m_CDOTAGameRules_GetGameModeEntity(ent_id: i32) -> i32;
        pub fn dota_m_CDOTAGameRules_GetGameTime(ent_id: i32) -> f32;
        pub fn dota_m_CDOTAGameRules_GetIetmStockDuration(ent_id: i32, arg1: i32, arg2_ptr: *const u8, arg2_len: usize, arg3: i32) -> f32;
        pub fn dota_m_CDOTAGameRules_GetItemStockCount(ent_id: i32, arg1: i32, arg2_ptr: *const u8, arg2_len: usize, arg3: i32) -> i32;
        pub fn dota_m_CDOTAGameRules_GetItemStockTime(ent_id: i32, arg1: i32, arg2_ptr: *const u8, arg2_len: usize, arg3: i32) -> f32;
        pub fn dota_m_CDOTAGameRules_GetMatchSignoutComplete(ent_id: i32) -> i32;
        pub fn dota_m_CDOTAGameRules_GetNeutralInitialSpawnOffset(ent_id: i32) -> f32;
        pub fn dota_m_CDOTAGameRules_GetNextBountyRuneSpawnTime(ent_id: i32) -> f32;
        pub fn dota_m_CDOTAGameRules_GetNextRuneSpawnTime(ent_id: i32) -> f32;
        pub fn dota_m_CDOTAGameRules_GetNianTotalDamageTaken(ent_id: i32) -> i32;
        pub fn dota_m_CDOTAGameRules_GetStateTransitionTime(ent_id: i32) -> f32;
        pub fn dota_m_CDOTAGameRules_GetTimeOfDay(ent_id: i32) -> f32;
        pub fn dota_m_CDOTAGameRules_GetWeatherWindDirection(ent_id: i32, out_xyz: *mut f32);
        pub fn dota_m_CDOTAGameRules_IncreaseItemStock(ent_id: i32, arg1: i32, arg2_ptr: *const u8, arg2_len: usize, arg3: i32, arg4: i32);
        pub fn dota_m_CDOTAGameRules_IsCheatMode(ent_id: i32) -> i32;
        pub fn dota_m_CDOTAGameRules_IsDaytime(ent_id: i32) -> i32;
        pub fn dota_m_CDOTAGameRules_IsDev(ent_id: i32) -> i32;
        pub fn dota_m_CDOTAGameRules_IsGamePaused(ent_id: i32) -> i32;
        pub fn dota_m_CDOTAGameRules_IsHeroEnabledViaLists(ent_id: i32, arg1_ptr: *const u8, arg1_len: usize) -> i32;
        pub fn dota_m_CDOTAGameRules_IsHeroRespawnEnabled(ent_id: i32) -> i32;
        pub fn dota_m_CDOTAGameRules_IsInBanPhase(ent_id: i32) -> i32;
        pub fn dota_m_CDOTAGameRules_IsItemInWhiteList(ent_id: i32, arg1_ptr: *const u8, arg1_len: usize) -> i32;
        pub fn dota_m_CDOTAGameRules_IsNightstalkerNight(ent_id: i32) -> i32;
        pub fn dota_m_CDOTAGameRules_IsSuggestAbilitiesEnabled(ent_id: i32) -> i32;
        pub fn dota_m_CDOTAGameRules_IsSuggestItemsEnabled(ent_id: i32) -> i32;
        pub fn dota_m_CDOTAGameRules_IsTemporaryNight(ent_id: i32) -> i32;
        pub fn dota_m_CDOTAGameRules_LockCustomGameSetupTeamAssignment(ent_id: i32, arg1: i32);
        pub fn dota_m_CDOTAGameRules_MakeTeamLose(ent_id: i32, arg1: i32);
        pub fn dota_m_CDOTAGameRules_ModifyGoldFiltered(ent_id: i32, arg1: i32, arg2: i32, arg3: i32, arg4: i32) -> i32;
        pub fn dota_m_CDOTAGameRules_NumDroppedItems(ent_id: i32) -> i32;
        pub fn dota_m_CDOTAGameRules_PlayerHasCustomGameHostPrivileges(ent_id: i32, arg1: i32) -> i32;
        pub fn dota_m_CDOTAGameRules_Playtesting_UpdateAddOnKeyValues(ent_id: i32);
        pub fn dota_m_CDOTAGameRules_PrepareSpawners(ent_id: i32, arg1: f32);
        pub fn dota_m_CDOTAGameRules_RemoveFakeClient(ent_id: i32, arg1: i32);
        pub fn dota_m_CDOTAGameRules_RemoveHeroFromBlacklist(ent_id: i32, arg1_ptr: *const u8, arg1_len: usize);
        pub fn dota_m_CDOTAGameRules_RemoveHeroFromWhitelist(ent_id: i32, arg1_ptr: *const u8, arg1_len: usize);
        pub fn dota_m_CDOTAGameRules_RemoveHeroIDFromBlacklist(ent_id: i32, arg1: i32);
        pub fn dota_m_CDOTAGameRules_RemoveHeroIDFromWhitelist(ent_id: i32, arg1: i32);
        pub fn dota_m_CDOTAGameRules_RemoveItemFromWhiteList(ent_id: i32, arg1_ptr: *const u8, arg1_len: usize);
        pub fn dota_m_CDOTAGameRules_ResetDefeated(ent_id: i32);
        pub fn dota_m_CDOTAGameRules_ResetGameTime(ent_id: i32);
        pub fn dota_m_CDOTAGameRules_ResetPlayer(ent_id: i32, arg1: i32);
        pub fn dota_m_CDOTAGameRules_ResetToCustomGameSetup(ent_id: i32);
        pub fn dota_m_CDOTAGameRules_ResetToHeroSelection(ent_id: i32);
        pub fn dota_m_CDOTAGameRules_SendCustomMessage(ent_id: i32, arg1_ptr: *const u8, arg1_len: usize, arg2: i32, arg3: i32);
        pub fn dota_m_CDOTAGameRules_SendCustomMessageToTeam(ent_id: i32, arg1_ptr: *const u8, arg1_len: usize, arg2: i32, arg3: i32, arg4: i32);
        pub fn dota_m_CDOTAGameRules_SetAllowOutpostBonuses(ent_id: i32, arg1: i32);
        pub fn dota_m_CDOTAGameRules_SetCreepMinimapIconScale(ent_id: i32, arg1: f32);
        pub fn dota_m_CDOTAGameRules_SetCreepSpawningEnabled(ent_id: i32, arg1: i32);
        pub fn dota_m_CDOTAGameRules_SetCustomGameAccountRecordSaveFunction(ent_id: i32, arg1: i32, arg2: i32);
        pub fn dota_m_CDOTAGameRules_SetCustomGameAllowBattleMusic(ent_id: i32, arg1: i32);
        pub fn dota_m_CDOTAGameRules_SetCustomGameAllowHeroPickMusic(ent_id: i32, arg1: i32);
        pub fn dota_m_CDOTAGameRules_SetCustomGameAllowMusicAtGameStart(ent_id: i32, arg1: i32);
        pub fn dota_m_CDOTAGameRules_SetCustomGameAllowSecondaryAbilitiesOnOtherUnits(ent_id: i32, arg1: i32);
        pub fn dota_m_CDOTAGameRules_SetCustomGameBansPerTeam(ent_id: i32, arg1: i32);
        pub fn dota_m_CDOTAGameRules_SetCustomGameDifficulty(ent_id: i32, arg1: i32);
        pub fn dota_m_CDOTAGameRules_SetCustomGameEndDelay(ent_id: i32, arg1: f32);
        pub fn dota_m_CDOTAGameRules_SetCustomGameSetupAutoLaunchDelay(ent_id: i32, arg1: f32);
        pub fn dota_m_CDOTAGameRules_SetCustomGameSetupRemainingTime(ent_id: i32, arg1: f32);
        pub fn dota_m_CDOTAGameRules_SetCustomGameSetupTimeout(ent_id: i32, until_FinishCustomGameSetup_is_called: f32);
        pub fn dota_m_CDOTAGameRules_SetCustomGameTeamMaxPlayers(ent_id: i32, arg1: i32, arg2: i32);
        pub fn dota_m_CDOTAGameRules_SetCustomVictoryMessage(ent_id: i32, arg1_ptr: *const u8, arg1_len: usize);
        pub fn dota_m_CDOTAGameRules_SetCustomVictoryMessageDuration(ent_id: i32, arg1: f32);
        pub fn dota_m_CDOTAGameRules_SetEnableAlternateHeroGrids(ent_id: i32, arg1: i32);
        pub fn dota_m_CDOTAGameRules_SetEventMetadataCustomTable(ent_id: i32, table_hMetadataTable: i32) -> i32;
        pub fn dota_m_CDOTAGameRules_SetEventSignoutCustomTable(ent_id: i32, table_hMetadataTable: i32) -> i32;
        pub fn dota_m_CDOTAGameRules_SetFilterMoreGold(ent_id: i32, arg1: i32);
        pub fn dota_m_CDOTAGameRules_SetFirstBloodActive(ent_id: i32, arg1: i32);
        pub fn dota_m_CDOTAGameRules_SetGameWinner(ent_id: i32, arg1: i32);
        pub fn dota_m_CDOTAGameRules_SetGlyphCooldown(ent_id: i32, arg1: i32, arg2: f32);
        pub fn dota_m_CDOTAGameRules_SetGoldPerTick(ent_id: i32, arg1: i32);
        pub fn dota_m_CDOTAGameRules_SetGoldTickTime(ent_id: i32, arg1: f32);
        pub fn dota_m_CDOTAGameRules_SetHeroMinimapIconScale(ent_id: i32, arg1: f32);
        pub fn dota_m_CDOTAGameRules_SetHeroRespawnEnabled(ent_id: i32, arg1: i32);
        pub fn dota_m_CDOTAGameRules_SetHeroSelectPenaltyTime(ent_id: i32, arg1: f32);
        pub fn dota_m_CDOTAGameRules_SetHeroSelectionTime(ent_id: i32, arg1: f32);
        pub fn dota_m_CDOTAGameRules_SetHideBlacklistedHeroes(ent_id: i32, arg1: i32);
        pub fn dota_m_CDOTAGameRules_SetHideKillMessageHeaders(ent_id: i32, arg1: i32);
        pub fn dota_m_CDOTAGameRules_SetIgnoreLobbyTeamsInCustomGame(ent_id: i32, arg1: i32);
        pub fn dota_m_CDOTAGameRules_SetItemStockCount(ent_id: i32, arg1: i32, arg2: i32, arg3_ptr: *const u8, arg3_len: usize, arg4: i32);
        pub fn dota_m_CDOTAGameRules_SetNeutralInitialSpawnOffset(ent_id: i32, arg1: f32);
        pub fn dota_m_CDOTAGameRules_SetNextBountyRuneSpawnTime(ent_id: i32, arg1: f32);
        pub fn dota_m_CDOTAGameRules_SetNextRuneSpawnTime(ent_id: i32, arg1: f32);
        pub fn dota_m_CDOTAGameRules_SetOverlayHealthBarUnit(ent_id: i32, arg1: i32, arg2: i32);
        pub fn dota_m_CDOTAGameRules_SetPostGameColumns(ent_id: i32, arg1: i32) -> i32;
        pub fn dota_m_CDOTAGameRules_SetPostGameLayout(ent_id: i32, arg1: i32);
        pub fn dota_m_CDOTAGameRules_SetPostGameTeamScores(ent_id: i32, arg1: i32) -> i32;
        pub fn dota_m_CDOTAGameRules_SetPostGameTime(ent_id: i32, arg1: f32);
        pub fn dota_m_CDOTAGameRules_SetPreGameTime(ent_id: i32, arg1: f32);
        pub fn dota_m_CDOTAGameRules_SetRiverPaint(ent_id: i32, arg1: i32, arg2: f32);
        pub fn dota_m_CDOTAGameRules_SetRuneMinimapIconScale(ent_id: i32, arg1: f32);
        pub fn dota_m_CDOTAGameRules_SetRuneSpawnTime(ent_id: i32, arg1: f32);
        pub fn dota_m_CDOTAGameRules_SetSafeToLeave(ent_id: i32, arg1: i32);
        pub fn dota_m_CDOTAGameRules_SetSameHeroSelectionEnabled(ent_id: i32, arg1: i32);
        pub fn dota_m_CDOTAGameRules_SetShowcaseTime(ent_id: i32, arg1: f32);
        pub fn dota_m_CDOTAGameRules_SetSpeechUseSpawnInsteadOfRespawnConcept(ent_id: i32, arg1: i32);
        pub fn dota_m_CDOTAGameRules_SetStartingGold(ent_id: i32, arg1: i32);
        pub fn dota_m_CDOTAGameRules_SetStrategyTime(ent_id: i32, arg1: f32);
        pub fn dota_m_CDOTAGameRules_SetSuggestAbilitiesEnabled(ent_id: i32, arg1: i32);
        pub fn dota_m_CDOTAGameRules_SetSuggestItemsEnabled(ent_id: i32, arg1: i32);
        pub fn dota_m_CDOTAGameRules_SetTimeOfDay(ent_id: i32, arg1: f32);
        pub fn dota_m_CDOTAGameRules_SetTreeRegrowTime(ent_id: i32, arg1: f32);
        pub fn dota_m_CDOTAGameRules_SetUseBaseGoldBountyOnHeroes(ent_id: i32, arg1: i32);
        pub fn dota_m_CDOTAGameRules_SetUseCustomHeroXPValues(ent_id: i32, arg1: i32);
        pub fn dota_m_CDOTAGameRules_SetUseUniversalShopMode(ent_id: i32, arg1: i32);
        pub fn dota_m_CDOTAGameRules_SetWeatherWindDirection(ent_id: i32, arg1_x: f32, arg1_y: f32, arg1_z: f32);
        pub fn dota_m_CDOTAGameRules_SetWhiteListEnabled(ent_id: i32, arg1: i32);
        pub fn dota_m_CDOTAGameRules_ShouldHideBlacklistedHeroes(ent_id: i32) -> i32;
        pub fn dota_m_CDOTAGameRules_SpawnAndReleaseCreeps(ent_id: i32);
        pub fn dota_m_CDOTAGameRules_SpawnNeutralCreeps(ent_id: i32);
        pub fn dota_m_CDOTAGameRules_State_Get(ent_id: i32) -> i32;
        pub fn dota_m_CDOTAPlayerController_CheckForCourierSpawning(ent_id: i32, hHero: i32) -> i32;
        pub fn dota_m_CDOTAPlayerController_GetAssignedHero(ent_id: i32) -> i32;
        pub fn dota_m_CDOTAPlayerController_GetPlayerID(ent_id: i32) -> i32;
        pub fn dota_m_CDOTAPlayerController_MakeRandomHeroSelection(ent_id: i32);
        pub fn dota_m_CDOTAPlayerController_SetAssignedHeroEntity(ent_id: i32, hHero: i32);
        pub fn dota_m_CDOTAPlayerController_SetKillCamUnit(ent_id: i32, hEntity: i32);
        pub fn dota_m_CDOTAPlayerController_SetMusicStatus(ent_id: i32, nMusicStatus: i32, flIntensity: f32);
        pub fn dota_m_CDOTAPlayerController_SetSelectedHero(ent_id: i32, pszHeroName_ptr: *const u8, pszHeroName_len: usize);
        pub fn dota_m_CDOTAPlayerController_SpawnCourierAtPosition(ent_id: i32, vLocation_x: f32, vLocation_y: f32, vLocation_z: f32) -> i32;
        pub fn dota_m_CDOTATutorial_AddBot(ent_id: i32, arg1_ptr: *const u8, arg1_len: usize, arg2_ptr: *const u8, arg2_len: usize, arg3_ptr: *const u8, arg3_len: usize, arg4: i32) -> i32;
        pub fn dota_m_CDOTATutorial_AddQuest(ent_id: i32, arg1_ptr: *const u8, arg1_len: usize, arg2: i32, arg3_ptr: *const u8, arg3_len: usize, arg4_ptr: *const u8, arg4_len: usize);
        pub fn dota_m_CDOTATutorial_AddShopWhitelistItem(ent_id: i32, arg1_ptr: *const u8, arg1_len: usize);
        pub fn dota_m_CDOTATutorial_CompleteQuest(ent_id: i32, arg1_ptr: *const u8, arg1_len: usize);
        pub fn dota_m_CDOTATutorial_EnableCreepAggroViz(ent_id: i32, arg1: i32);
        pub fn dota_m_CDOTATutorial_EnablePlayerOffscreenTip(ent_id: i32, arg1: i32);
        pub fn dota_m_CDOTATutorial_EnableTowerAggroViz(ent_id: i32, arg1: i32);
        pub fn dota_m_CDOTATutorial_FinishTutorial(ent_id: i32);
        pub fn dota_m_CDOTATutorial_ForceGameStart(ent_id: i32);
        pub fn dota_m_CDOTATutorial_IsItemInWhiteList(ent_id: i32, arg1_ptr: *const u8, arg1_len: usize) -> i32;
        pub fn dota_m_CDOTATutorial_RemoveShopWhitelistItem(ent_id: i32, arg1_ptr: *const u8, arg1_len: usize);
        pub fn dota_m_CDOTATutorial_SelectHero(ent_id: i32, arg1_ptr: *const u8, arg1_len: usize);
        pub fn dota_m_CDOTATutorial_SelectPlayerTeam(ent_id: i32, arg1_ptr: *const u8, arg1_len: usize);
        pub fn dota_m_CDOTATutorial_SetItemGuide(ent_id: i32, arg1_ptr: *const u8, arg1_len: usize);
        pub fn dota_m_CDOTATutorial_SetOrModifyPlayerGold(ent_id: i32, arg1: i32, arg2: i32);
        pub fn dota_m_CDOTATutorial_SetQuickBuy(ent_id: i32, arg1_ptr: *const u8, arg1_len: usize);
        pub fn dota_m_CDOTATutorial_SetShopOpen(ent_id: i32, arg1: i32);
        pub fn dota_m_CDOTATutorial_SetTutorialConvar(ent_id: i32, arg1_ptr: *const u8, arg1_len: usize, arg2_ptr: *const u8, arg2_len: usize);
        pub fn dota_m_CDOTATutorial_SetTutorialUI(ent_id: i32, arg1: i32);
        pub fn dota_m_CDOTATutorial_SetWhiteListEnabled(ent_id: i32, arg1: i32);
        pub fn dota_m_CDOTATutorial_StartTutorialMode(ent_id: i32);
        pub fn dota_m_CDOTATutorial_UpgradePlayerAbility(ent_id: i32, arg1_ptr: *const u8, arg1_len: usize);
        pub fn dota_m_CDOTAVoteSystem_StartVote(ent_id: i32, arg1: i32);
        pub fn dota_m_CDOTA_Ability_Animation_Attack_SetPlaybackRate(ent_id: i32, flRate: f32);
        pub fn dota_m_CDOTA_Ability_Animation_TailSpin_SetPlaybackRate(ent_id: i32, flRate: f32);
        pub fn dota_m_CDOTA_Ability_DarkCarnival_Aghanim_Spear_LaunchSpear(ent_id: i32, vTarget_x: f32, vTarget_y: f32, vTarget_z: f32, vStart_x: f32, vStart_y: f32, vStart_z: f32);
        pub fn dota_m_CDOTA_Ability_DataDriven_ApplyDataDrivenModifier(ent_id: i32, hCaster: i32, hTarget: i32, pszModifierName_ptr: *const u8, pszModifierName_len: usize, hModifierTable: i32) -> i32;
        pub fn dota_m_CDOTA_Ability_DataDriven_ApplyDataDrivenThinker(ent_id: i32, hCaster: i32, vLocation_x: f32, vLocation_y: f32, vLocation_z: f32, pszModifierName_ptr: *const u8, pszModifierName_len: usize, hModifierTable: i32) -> i32;
        pub fn dota_m_CDOTA_Ability_Lua_CastFilterResult(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_Ability_Lua_CastFilterResultLocation(ent_id: i32, vLocation_x: f32, vLocation_y: f32, vLocation_z: f32) -> i32;
        pub fn dota_m_CDOTA_Ability_Lua_CastFilterResultTarget(ent_id: i32, hTarget: i32) -> i32;
        pub fn dota_m_CDOTA_Ability_Lua_GetAOERadius(ent_id: i32) -> f32;
        pub fn dota_m_CDOTA_Ability_Lua_GetAbilityChargeRestoreTime(ent_id: i32, iLevel: i32) -> f32;
        pub fn dota_m_CDOTA_Ability_Lua_GetCastAnimation(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_Ability_Lua_GetCastPoint(ent_id: i32) -> f32;
        pub fn dota_m_CDOTA_Ability_Lua_GetCastRange(ent_id: i32, vLocation_x: f32, vLocation_y: f32, vLocation_z: f32, hTarget: i32) -> i32;
        pub fn dota_m_CDOTA_Ability_Lua_GetCastRangeBonus(ent_id: i32, hTarget: i32, iPseudoCastRange: i32) -> i32;
        pub fn dota_m_CDOTA_Ability_Lua_GetChannelAnimation(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_Ability_Lua_GetChannelStartTime(ent_id: i32) -> f32;
        pub fn dota_m_CDOTA_Ability_Lua_GetChannelTime(ent_id: i32) -> f32;
        pub fn dota_m_CDOTA_Ability_Lua_GetChannelledHealthCostPerSecond(ent_id: i32, iLevel: i32) -> i32;
        pub fn dota_m_CDOTA_Ability_Lua_GetChannelledManaCostPerSecond(ent_id: i32, iLevel: i32) -> i32;
        pub fn dota_m_CDOTA_Ability_Lua_GetConceptRecipientType(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_Ability_Lua_GetCooldown(ent_id: i32, iLevel: i32) -> f32;
        pub fn dota_m_CDOTA_Ability_Lua_GetEffectiveCastRange(ent_id: i32, vLocation_x: f32, vLocation_y: f32, vLocation_z: f32, hTarget: i32) -> i32;
        pub fn dota_m_CDOTA_Ability_Lua_GetGoldCost(ent_id: i32, iLevel: i32) -> i32;
        pub fn dota_m_CDOTA_Ability_Lua_GetHealthCost(ent_id: i32, iLevel: i32) -> i32;
        pub fn dota_m_CDOTA_Ability_Lua_GetManaCost(ent_id: i32, iLevel: i32) -> i32;
        pub fn dota_m_CDOTA_Ability_Lua_GetPlaybackRateOverride(ent_id: i32) -> f32;
        pub fn dota_m_CDOTA_Ability_Lua_IsAttributeBonus(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_Ability_Lua_IsCosmetic(ent_id: i32, hEntity: i32) -> i32;
        pub fn dota_m_CDOTA_Ability_Lua_IsHiddenAbilityCastable(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_Ability_Lua_IsHiddenWhenStolen(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_Ability_Lua_IsRefreshable(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_Ability_Lua_IsStealable(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_Ability_Lua_OnAbilityPhaseInterrupted(ent_id: i32);
        pub fn dota_m_CDOTA_Ability_Lua_OnAbilityPhaseStart(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_Ability_Lua_OnAbilityPinged(ent_id: i32, nPlayerID: i32, bCtrlHeld: i32);
        pub fn dota_m_CDOTA_Ability_Lua_OnAbilityUpgrade(ent_id: i32, hUpgradeAbility: i32);
        pub fn dota_m_CDOTA_Ability_Lua_OnChannelFinish(ent_id: i32, bInterrupted: i32);
        pub fn dota_m_CDOTA_Ability_Lua_OnChannelThink(ent_id: i32, flInterval: f32);
        pub fn dota_m_CDOTA_Ability_Lua_OnHeroCalculateStatBonus(ent_id: i32);
        pub fn dota_m_CDOTA_Ability_Lua_OnHeroDiedNearby(ent_id: i32, unit: i32, attacker: i32, table: i32);
        pub fn dota_m_CDOTA_Ability_Lua_OnHeroLevelUp(ent_id: i32);
        pub fn dota_m_CDOTA_Ability_Lua_OnInventoryContentsChanged(ent_id: i32);
        pub fn dota_m_CDOTA_Ability_Lua_OnItemEquipped(ent_id: i32, hItem: i32);
        pub fn dota_m_CDOTA_Ability_Lua_OnOtherAbilityUpgraded(ent_id: i32);
        pub fn dota_m_CDOTA_Ability_Lua_OnOwnerDied(ent_id: i32);
        pub fn dota_m_CDOTA_Ability_Lua_OnOwnerSpawned(ent_id: i32);
        pub fn dota_m_CDOTA_Ability_Lua_OnProjectileHit(ent_id: i32, hTarget: i32, vLocation_x: f32, vLocation_y: f32, vLocation_z: f32) -> i32;
        pub fn dota_m_CDOTA_Ability_Lua_OnProjectileHitHandle(ent_id: i32, hTarget: i32, vLocation_x: f32, vLocation_y: f32, vLocation_z: f32, iProjectileHandle: i32) -> i32;
        pub fn dota_m_CDOTA_Ability_Lua_OnProjectileHit_ExtraData(ent_id: i32, hTarget: i32, vLocation_x: f32, vLocation_y: f32, vLocation_z: f32, table: i32) -> i32;
        pub fn dota_m_CDOTA_Ability_Lua_OnProjectileThink(ent_id: i32, vLocation_x: f32, vLocation_y: f32, vLocation_z: f32);
        pub fn dota_m_CDOTA_Ability_Lua_OnProjectileThinkHandle(ent_id: i32, iProjectileHandle: i32);
        pub fn dota_m_CDOTA_Ability_Lua_OnProjectileThink_ExtraData(ent_id: i32, vLocation_x: f32, vLocation_y: f32, vLocation_z: f32, table: i32);
        pub fn dota_m_CDOTA_Ability_Lua_OnSpellStart(ent_id: i32);
        pub fn dota_m_CDOTA_Ability_Lua_OnStolen(ent_id: i32, hSourceAbility: i32);
        pub fn dota_m_CDOTA_Ability_Lua_OnToggle(ent_id: i32);
        pub fn dota_m_CDOTA_Ability_Lua_OnUnStolen(ent_id: i32);
        pub fn dota_m_CDOTA_Ability_Lua_OnUpgrade(ent_id: i32);
        pub fn dota_m_CDOTA_Ability_Lua_OtherAbilitiesAlwaysInterruptChanneling(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_Ability_Lua_PiercesDebuffImmunity(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_Ability_Lua_ProcsMagicStick(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_Ability_Lua_RefreshAbilityValues(ent_id: i32);
        pub fn dota_m_CDOTA_Ability_Lua_RequiresFacing(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_Ability_Lua_ResetToggleOnRespawn(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_Ability_Lua_SpeakTrigger(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_Ability_Nian_Dive_SetPlaybackRate(ent_id: i32, flRate: f32);
        pub fn dota_m_CDOTA_Ability_Nian_Leap_SetPlaybackRate(ent_id: i32, flRate: f32);
        pub fn dota_m_CDOTA_Ability_Nian_Roar_GetCastCount(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_AddAbility(ent_id: i32, pszAbilityName_ptr: *const u8, pszAbilityName_len: usize) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_AddActivityModifier(ent_id: i32, szName_ptr: *const u8, szName_len: usize);
        pub fn dota_m_CDOTA_BaseNPC_AddItem(ent_id: i32, hItem: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_AddItemByName(ent_id: i32, pszItemName_ptr: *const u8, pszItemName_len: usize) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_AddNewModifier(ent_id: i32, hCaster: i32, hAbility: i32, pszScriptName_ptr: *const u8, pszScriptName_len: usize, hModifierTable: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_AddNoDraw(ent_id: i32);
        pub fn dota_m_CDOTA_BaseNPC_AddSpeechBubble(ent_id: i32, iBubble: i32, pszSpeech_ptr: *const u8, pszSpeech_len: usize, flDuration: f32, unOffsetX: i32, unOffsetY: i32);
        pub fn dota_m_CDOTA_BaseNPC_AlertNearbyUnits(ent_id: i32, hAttacker: i32, hAbility: i32);
        pub fn dota_m_CDOTA_BaseNPC_AngerNearbyUnits(ent_id: i32);
        pub fn dota_m_CDOTA_BaseNPC_AttackNoEarlierThan(ent_id: i32, flTime: f32, flTimeDisparityTolerance: f32);
        pub fn dota_m_CDOTA_BaseNPC_AttackReady(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_BoundingRadius2D(ent_id: i32) -> f32;
        pub fn dota_m_CDOTA_BaseNPC_CalculateGenericBonuses(ent_id: i32);
        pub fn dota_m_CDOTA_BaseNPC_CanBeSeenByAnyOpposingTeam(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_CanEntityBeSeenByMyTeam(ent_id: i32, hEntity: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_CanSellItems(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_CastAbilityImmediately(ent_id: i32, hAbility: i32, iPlayerIndex: i32);
        pub fn dota_m_CDOTA_BaseNPC_CastAbilityNoTarget(ent_id: i32, hAbility: i32, iPlayerIndex: i32);
        pub fn dota_m_CDOTA_BaseNPC_CastAbilityOnPosition(ent_id: i32, vPosition_x: f32, vPosition_y: f32, vPosition_z: f32, hAbility: i32, iPlayerIndex: i32);
        pub fn dota_m_CDOTA_BaseNPC_CastAbilityOnTarget(ent_id: i32, hTarget: i32, hAbility: i32, iPlayerIndex: i32);
        pub fn dota_m_CDOTA_BaseNPC_CastAbilityToggle(ent_id: i32, hAbility: i32, iPlayerIndex: i32);
        pub fn dota_m_CDOTA_BaseNPC_ChangeTeam(ent_id: i32, iTeamNum: i32);
        pub fn dota_m_CDOTA_BaseNPC_ClearActivityModifiers(ent_id: i32);
        pub fn dota_m_CDOTA_BaseNPC_ConsumeItem(ent_id: i32, hItem: i32);
        pub fn dota_m_CDOTA_BaseNPC_DestroyAllSpeechBubbles(ent_id: i32);
        pub fn dota_m_CDOTA_BaseNPC_DisassembleItem(ent_id: i32, hItem: i32);
        pub fn dota_m_CDOTA_BaseNPC_DropItemAtPosition(ent_id: i32, vDest_x: f32, vDest_y: f32, vDest_z: f32, hItem: i32);
        pub fn dota_m_CDOTA_BaseNPC_DropItemAtPositionImmediate(ent_id: i32, hItem: i32, vPosition_x: f32, vPosition_y: f32, vPosition_z: f32);
        pub fn dota_m_CDOTA_BaseNPC_EjectItemFromStash(ent_id: i32, hItem: i32);
        pub fn dota_m_CDOTA_BaseNPC_FaceTowards(ent_id: i32, vTarget_x: f32, vTarget_y: f32, vTarget_z: f32);
        pub fn dota_m_CDOTA_BaseNPC_FadeGesture(ent_id: i32, nActivity: i32);
        pub fn dota_m_CDOTA_BaseNPC_FindAbilityByName(ent_id: i32, pAbilityName_ptr: *const u8, pAbilityName_len: usize) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_FindItemInInventory(ent_id: i32, pszItemName_ptr: *const u8, pszItemName_len: usize) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_FindModifierByName(ent_id: i32, pszScriptName_ptr: *const u8, pszScriptName_len: usize) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_FindModifierByNameAndCaster(ent_id: i32, pszScriptName_ptr: *const u8, pszScriptName_len: usize, hCaster: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_ForceKill(ent_id: i32, bReincarnate: i32);
        pub fn dota_m_CDOTA_BaseNPC_ForcePlayActivityOnce(ent_id: i32, nActivity: i32);
        pub fn dota_m_CDOTA_BaseNPC_GetAbilityByIndex(ent_id: i32, iIndex: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_GetAbilityCount(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_GetAcquisitionRange(ent_id: i32) -> f32;
        pub fn dota_m_CDOTA_BaseNPC_GetAdditionalBattleMusicWeight(ent_id: i32) -> f32;
        pub fn dota_m_CDOTA_BaseNPC_GetAggroTarget(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_GetAttackAnimationPoint(ent_id: i32) -> f32;
        pub fn dota_m_CDOTA_BaseNPC_GetAttackCapability(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_GetAttackDamage(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_GetAttackRangeBuffer(ent_id: i32) -> f32;
        pub fn dota_m_CDOTA_BaseNPC_GetAttackSpeed(ent_id: i32, bIgnoreTempAttackSpeed: i32) -> f32;
        pub fn dota_m_CDOTA_BaseNPC_GetAttackTarget(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_GetAttacksPerSecond(ent_id: i32, bIgnoreTempAttackSpeed: i32) -> f32;
        pub fn dota_m_CDOTA_BaseNPC_GetAverageTrueAttackDamage(ent_id: i32, hTarget: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_GetBaseAttackRange(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_GetBaseAttackTime(ent_id: i32, bIgnoreModifiers: i32) -> f32;
        pub fn dota_m_CDOTA_BaseNPC_GetBaseDamageMax(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_GetBaseDamageMin(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_GetBaseDayTimeVisionRange(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_GetBaseHealthBarOffset(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_GetBaseHealthRegen(ent_id: i32) -> f32;
        pub fn dota_m_CDOTA_BaseNPC_GetBaseMagicalResistanceValue(ent_id: i32) -> f32;
        pub fn dota_m_CDOTA_BaseNPC_GetBaseMaxHealth(ent_id: i32) -> f32;
        pub fn dota_m_CDOTA_BaseNPC_GetBaseMoveSpeed(ent_id: i32) -> f32;
        pub fn dota_m_CDOTA_BaseNPC_GetBaseNightTimeVisionRange(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_GetBonusManaRegen(ent_id: i32) -> f32;
        pub fn dota_m_CDOTA_BaseNPC_GetCastPoint(ent_id: i32, bAttack: i32) -> f32;
        pub fn dota_m_CDOTA_BaseNPC_GetCastRangeBonus(ent_id: i32) -> f32;
        pub fn dota_m_CDOTA_BaseNPC_GetCloneSource(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_GetCollisionPadding(ent_id: i32) -> f32;
        pub fn dota_m_CDOTA_BaseNPC_GetCooldownReduction(ent_id: i32) -> f32;
        pub fn dota_m_CDOTA_BaseNPC_GetCreationTime(ent_id: i32) -> f32;
        pub fn dota_m_CDOTA_BaseNPC_GetCurrentActiveAbility(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_GetCurrentVisionRange(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_GetCursorCastTarget(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_GetCursorTargetingNothing(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_GetDamageMax(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_GetDamageMin(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_GetDayTimeVisionRange(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_GetDeathXP(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_GetDisplayAttackSpeed(ent_id: i32) -> f32;
        pub fn dota_m_CDOTA_BaseNPC_GetEvasion(ent_id: i32) -> f32;
        pub fn dota_m_CDOTA_BaseNPC_GetForceAttackTarget(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_GetGoldBounty(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_GetHasteFactor(ent_id: i32) -> f32;
        pub fn dota_m_CDOTA_BaseNPC_GetHealthDeficit(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_GetHealthPercent(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_GetHealthRegen(ent_id: i32) -> f32;
        pub fn dota_m_CDOTA_BaseNPC_GetHullRadius(ent_id: i32) -> f32;
        pub fn dota_m_CDOTA_BaseNPC_GetIdealSpeed(ent_id: i32) -> f32;
        pub fn dota_m_CDOTA_BaseNPC_GetIdealSpeedNoSlows(ent_id: i32) -> f32;
        pub fn dota_m_CDOTA_BaseNPC_GetIncreasedAttackSpeed(ent_id: i32, bIgnoreTempAttackSpeed: i32) -> f32;
        pub fn dota_m_CDOTA_BaseNPC_GetInitialGoalEntity(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_GetItemInSlot(ent_id: i32, i: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_GetLastAttackTime(ent_id: i32) -> f32;
        pub fn dota_m_CDOTA_BaseNPC_GetLastDamageTime(ent_id: i32) -> f32;
        pub fn dota_m_CDOTA_BaseNPC_GetLastIdleChangeTime(ent_id: i32) -> f32;
        pub fn dota_m_CDOTA_BaseNPC_GetLevel(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_GetMainControllingPlayer(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_GetMana(ent_id: i32) -> f32;
        pub fn dota_m_CDOTA_BaseNPC_GetManaPercent(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_GetManaRegen(ent_id: i32) -> f32;
        pub fn dota_m_CDOTA_BaseNPC_GetMaxMana(ent_id: i32) -> f32;
        pub fn dota_m_CDOTA_BaseNPC_GetMaximumGoldBounty(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_GetMinimumGoldBounty(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_GetModelRadius(ent_id: i32) -> f32;
        pub fn dota_m_CDOTA_BaseNPC_GetModifierCount(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_GetModifierStackCount(ent_id: i32, pszScriptName_ptr: *const u8, pszScriptName_len: usize, hCaster: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_GetMoveSpeedModifier(ent_id: i32, flBaseSpeed: f32, bReturnUnslowed: i32) -> f32;
        pub fn dota_m_CDOTA_BaseNPC_GetMustReachEachGoalEntity(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_GetNeverMoveToClearSpace(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_GetNightTimeVisionRange(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_GetOpposingTeamNumber(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_GetPaddedCollisionRadius(ent_id: i32) -> f32;
        pub fn dota_m_CDOTA_BaseNPC_GetPhysicalArmorBaseValue(ent_id: i32) -> f32;
        pub fn dota_m_CDOTA_BaseNPC_GetPhysicalArmorValue(ent_id: i32, bIgnoreBase: i32) -> f32;
        pub fn dota_m_CDOTA_BaseNPC_GetPlayerOwner(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_GetPlayerOwnerID(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_GetProjectileSpeed(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_GetRangeToUnit(ent_id: i32, hNPC: i32) -> f32;
        pub fn dota_m_CDOTA_BaseNPC_GetRemainingPathLength(ent_id: i32) -> f32;
        pub fn dota_m_CDOTA_BaseNPC_GetSecondsPerAttack(ent_id: i32, bIgnoreTempAttackSpeed: i32) -> f32;
        pub fn dota_m_CDOTA_BaseNPC_GetSpellAmplification(ent_id: i32, bBaseOnly: i32) -> f32;
        pub fn dota_m_CDOTA_BaseNPC_GetStatusResistance(ent_id: i32) -> f32;
        pub fn dota_m_CDOTA_BaseNPC_GetTotalPurchasedUpgradeGoldCost(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_GiveMana(ent_id: i32, flMana: f32);
        pub fn dota_m_CDOTA_BaseNPC_HasAbility(ent_id: i32, pszAbilityName_ptr: *const u8, pszAbilityName_len: usize) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_HasAnyActiveAbilities(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_HasAttackCapability(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_HasFlyMovementCapability(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_HasFlyingVision(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_HasGroundMovementCapability(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_HasInventory(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_HasItemInInventory(ent_id: i32, pItemName_ptr: *const u8, pItemName_len: usize) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_HasModifier(ent_id: i32, pszScriptName_ptr: *const u8, pszScriptName_len: usize) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_HasMovementCapability(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_HasScepter(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_Heal(ent_id: i32, flAmount: f32, hInflictor: i32);
        pub fn dota_m_CDOTA_BaseNPC_HealWithParams(ent_id: i32, flAmount: f32, hInflictor: i32, bLifesteal: i32, bAmplify: i32, hSource: i32, bSpellLifesteal: i32);
        pub fn dota_m_CDOTA_BaseNPC_Hold(ent_id: i32);
        pub fn dota_m_CDOTA_BaseNPC_Interrupt(ent_id: i32);
        pub fn dota_m_CDOTA_BaseNPC_InterruptChannel(ent_id: i32);
        pub fn dota_m_CDOTA_BaseNPC_InterruptMotionControllers(ent_id: i32, bFindClearSpace: i32);
        pub fn dota_m_CDOTA_BaseNPC_IsAbilitySlotReserved(ent_id: i32, iIndex: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_IsAlive(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_IsAncient(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_IsAttackImmune(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_IsAttacking(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_IsAttackingEntity(ent_id: i32, hEntity: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_IsBarracks(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_IsBlind(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_IsBlockDisabled(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_IsBoss(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_IsBossCreature(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_IsBuilding(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_IsChanneling(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_IsClone(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_IsCommandRestricted(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_IsConsideredHero(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_IsControllableByAnyPlayer(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_IsCourier(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_IsCreature(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_IsCreep(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_IsCreepHero(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_IsCurrentlyHorizontalMotionControlled(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_IsCurrentlyVerticalMotionControlled(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_IsDebuffImmune(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_IsDisarmed(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_IsDominated(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_IsEvadeDisabled(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_IsFeared(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_IsFort(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_IsFrozen(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_IsHero(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_IsHeroWard(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_IsHexed(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_IsIdle(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_IsIllusion(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_IsInRangeOfShop(ent_id: i32, nShopType: i32, bPhysical: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_IsInvisible(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_IsInvulnerable(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_IsLowAttackPriority(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_IsMagicImmune(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_IsMovementImpaired(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_IsMoving(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_IsMuted(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_IsNeutralUnitType(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_IsNightmared(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_IsOpposingTeam(ent_id: i32, nTeam: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_IsOther(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_IsOutOfGame(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_IsOwnedByAnyPlayer(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_IsPhantom(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_IsPhantomBlocker(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_IsPhased(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_IsPositionInRange(ent_id: i32, vPosition_x: f32, vPosition_y: f32, vPosition_z: f32, flRange: f32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_IsRangedAttacker(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_IsRealHero(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_IsReincarnating(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_IsRooted(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_IsShrine(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_IsSilenced(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_IsSpeciallyDeniable(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_IsSpeciallyUndeniable(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_IsStrongIllusion(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_IsStunned(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_IsSummoned(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_IsTaunted(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_IsTempestDouble(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_IsTower(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_IsUnableToMiss(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_IsUnselectable(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_IsUntargetableFrom(ent_id: i32, pTargettingSource: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_IsWard(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_IsZombie(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_Kill(ent_id: i32, hAbility: i32, hAttacker: i32);
        pub fn dota_m_CDOTA_BaseNPC_MakeIllusion(ent_id: i32);
        pub fn dota_m_CDOTA_BaseNPC_MakePhantomBlocker(ent_id: i32);
        pub fn dota_m_CDOTA_BaseNPC_MakeVisibleDueToAttack(ent_id: i32, iTeam: i32, flRadius: f32);
        pub fn dota_m_CDOTA_BaseNPC_MakeVisibleToTeam(ent_id: i32, iTeam: i32, flDuration: f32);
        pub fn dota_m_CDOTA_BaseNPC_ManageModelChanges(ent_id: i32);
        pub fn dota_m_CDOTA_BaseNPC_ModifyHealth(ent_id: i32, iDesiredHealthValue: i32, hAbility: i32, bLethal: i32, iAdditionalFlags: i32);
        pub fn dota_m_CDOTA_BaseNPC_MoveToNPC(ent_id: i32, hNPC: i32);
        pub fn dota_m_CDOTA_BaseNPC_MoveToNPCToGiveItem(ent_id: i32, hNPC: i32, hItem: i32);
        pub fn dota_m_CDOTA_BaseNPC_MoveToPosition(ent_id: i32, vDest_x: f32, vDest_y: f32, vDest_z: f32);
        pub fn dota_m_CDOTA_BaseNPC_MoveToPositionAggressive(ent_id: i32, vDest_x: f32, vDest_y: f32, vDest_z: f32);
        pub fn dota_m_CDOTA_BaseNPC_MoveToTargetToAttack(ent_id: i32, hTarget: i32);
        pub fn dota_m_CDOTA_BaseNPC_NoHealthBar(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_NoTeamMoveTo(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_NoTeamSelect(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_NoUnitCollision(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_NotOnMinimap(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_NotOnMinimapForEnemies(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_NotifyWearablesOfModelChange(ent_id: i32, bOriginalModel: i32);
        pub fn dota_m_CDOTA_BaseNPC_OnCommandMoveToDirection(ent_id: i32, vPos_x: f32, vPos_y: f32, vPos_z: f32);
        pub fn dota_m_CDOTA_BaseNPC_PassivesDisabled(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_PatrolToPosition(ent_id: i32, vDest_x: f32, vDest_y: f32, vDest_z: f32);
        pub fn dota_m_CDOTA_BaseNPC_PerformAttack(ent_id: i32, hTarget: i32, bUseCastAttackOrb: i32, bProcessProcs: i32, bSkipCooldown: i32, bIgnoreInvis: i32, bUseProjectile: i32, bFakeAttack: i32, bNeverMiss: i32) -> f32;
        pub fn dota_m_CDOTA_BaseNPC_PickupDroppedItem(ent_id: i32, hItem: i32);
        pub fn dota_m_CDOTA_BaseNPC_PickupRune(ent_id: i32, hItem: i32);
        pub fn dota_m_CDOTA_BaseNPC_PlayVCD(ent_id: i32, pVCD_ptr: *const u8, pVCD_len: usize);
        pub fn dota_m_CDOTA_BaseNPC_ProvidesVision(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_Purge(ent_id: i32, bRemovePositiveBuffs: i32, bRemoveDebuffs: i32, bFrameOnly: i32, bRemoveStuns: i32, bRemoveExceptions: i32);
        pub fn dota_m_CDOTA_BaseNPC_QueueConcept(ent_id: i32, flDelay: f32, hCriteriaTable: i32, hCompletionCallbackFn: i32, hContext: i32, hCallbackInfo: i32);
        pub fn dota_m_CDOTA_BaseNPC_QueueTeamConcept(ent_id: i32, flDelay: f32, hCriteriaTable: i32, hCompletionCallbackFn: i32, hContext: i32, hCallbackInfo: i32);
        pub fn dota_m_CDOTA_BaseNPC_QueueTeamConceptNoSpectators(ent_id: i32, flDelay: f32, hCriteriaTable: i32, hCompletionCallbackFn: i32, hContext: i32, hCallbackInfo: i32);
        pub fn dota_m_CDOTA_BaseNPC_RemoveAbility(ent_id: i32, pszAbilityName_ptr: *const u8, pszAbilityName_len: usize);
        pub fn dota_m_CDOTA_BaseNPC_RemoveAbilityByHandle(ent_id: i32, hAbility: i32);
        pub fn dota_m_CDOTA_BaseNPC_RemoveAbilityFromIndex(ent_id: i32, iIndex: i32);
        pub fn dota_m_CDOTA_BaseNPC_RemoveAbilityFromIndexByName(ent_id: i32, pszAbilityName_ptr: *const u8, pszAbilityName_len: usize);
        pub fn dota_m_CDOTA_BaseNPC_RemoveAllModifiers(ent_id: i32, targets: i32, bNow: i32, bPermanent: i32, bDeath: i32);
        pub fn dota_m_CDOTA_BaseNPC_RemoveAllModifiersOfName(ent_id: i32, pszScriptName_ptr: *const u8, pszScriptName_len: usize);
        pub fn dota_m_CDOTA_BaseNPC_RemoveGesture(ent_id: i32, nActivity: i32);
        pub fn dota_m_CDOTA_BaseNPC_RemoveHorizontalMotionController(ent_id: i32, hBuff: i32);
        pub fn dota_m_CDOTA_BaseNPC_RemoveItem(ent_id: i32, hItem: i32);
        pub fn dota_m_CDOTA_BaseNPC_RemoveModifierByName(ent_id: i32, pszScriptName_ptr: *const u8, pszScriptName_len: usize);
        pub fn dota_m_CDOTA_BaseNPC_RemoveModifierByNameAndCaster(ent_id: i32, pszScriptName_ptr: *const u8, pszScriptName_len: usize, hCaster: i32);
        pub fn dota_m_CDOTA_BaseNPC_RemoveNoDraw(ent_id: i32);
        pub fn dota_m_CDOTA_BaseNPC_RemoveVerticalMotionController(ent_id: i32, hBuff: i32);
        pub fn dota_m_CDOTA_BaseNPC_ReserveAbilitySlot(ent_id: i32, iIndex: i32);
        pub fn dota_m_CDOTA_BaseNPC_RespawnUnit(ent_id: i32);
        pub fn dota_m_CDOTA_BaseNPC_Script_GetAttackRange(ent_id: i32) -> f32;
        pub fn dota_m_CDOTA_BaseNPC_Script_GetMagicalArmorValue(ent_id: i32, inflictor: i32) -> f32;
        pub fn dota_m_CDOTA_BaseNPC_Script_IsDeniable(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_Script_ReduceMana(ent_id: i32, flMana: f32, hAbility: i32) -> f32;
        pub fn dota_m_CDOTA_BaseNPC_SellItem(ent_id: i32, hItem: i32);
        pub fn dota_m_CDOTA_BaseNPC_SetAbilityByIndex(ent_id: i32, hAbility: i32, iIndex: i32);
        pub fn dota_m_CDOTA_BaseNPC_SetAcquisitionRange(ent_id: i32, nRange: i32);
        pub fn dota_m_CDOTA_BaseNPC_SetAdditionalBattleMusicWeight(ent_id: i32, flWeight: f32);
        pub fn dota_m_CDOTA_BaseNPC_SetAggroTarget(ent_id: i32, hAggroTarget: i32);
        pub fn dota_m_CDOTA_BaseNPC_SetAttackCapability(ent_id: i32, iAttackCapabilities: i32);
        pub fn dota_m_CDOTA_BaseNPC_SetAttacking(ent_id: i32, hAttackTarget: i32);
        pub fn dota_m_CDOTA_BaseNPC_SetBaseAttackTime(ent_id: i32, flBaseAttackTime: f32);
        pub fn dota_m_CDOTA_BaseNPC_SetBaseDamageMax(ent_id: i32, nMax: i32);
        pub fn dota_m_CDOTA_BaseNPC_SetBaseDamageMin(ent_id: i32, nMin: i32);
        pub fn dota_m_CDOTA_BaseNPC_SetBaseHealthRegen(ent_id: i32, flHealthRegen: f32);
        pub fn dota_m_CDOTA_BaseNPC_SetBaseMagicalResistanceValue(ent_id: i32, flMagicalResistanceValue: f32);
        pub fn dota_m_CDOTA_BaseNPC_SetBaseManaRegen(ent_id: i32, flManaRegen: f32);
        pub fn dota_m_CDOTA_BaseNPC_SetBaseMaxHealth(ent_id: i32, flBaseMaxHealth: f32);
        pub fn dota_m_CDOTA_BaseNPC_SetBaseMoveSpeed(ent_id: i32, iMoveSpeed: i32);
        pub fn dota_m_CDOTA_BaseNPC_SetCanSellItems(ent_id: i32, bCanSell: i32);
        pub fn dota_m_CDOTA_BaseNPC_SetControllableByAllPlayers(ent_id: i32, bControllableByAllPlayers: i32);
        pub fn dota_m_CDOTA_BaseNPC_SetControllableByPlayer(ent_id: i32, nPlayerID: i32, bSkipAdjustingPosition: i32);
        pub fn dota_m_CDOTA_BaseNPC_SetCursorCastTarget(ent_id: i32, hEntity: i32);
        pub fn dota_m_CDOTA_BaseNPC_SetCursorPosition(ent_id: i32, vLocation_x: f32, vLocation_y: f32, vLocation_z: f32);
        pub fn dota_m_CDOTA_BaseNPC_SetCursorTargetingNothing(ent_id: i32, bTargetingNothing: i32);
        pub fn dota_m_CDOTA_BaseNPC_SetCustomHealthLabel(ent_id: i32, pLabel_ptr: *const u8, pLabel_len: usize, r: i32, g: i32, b: i32);
        pub fn dota_m_CDOTA_BaseNPC_SetDayTimeVisionRange(ent_id: i32, iRange: i32);
        pub fn dota_m_CDOTA_BaseNPC_SetDeathXP(ent_id: i32, iXPBounty: i32);
        pub fn dota_m_CDOTA_BaseNPC_SetFollowRange(ent_id: i32, flFollowRange: f32);
        pub fn dota_m_CDOTA_BaseNPC_SetForceAttackTarget(ent_id: i32, hNPC: i32);
        pub fn dota_m_CDOTA_BaseNPC_SetForceAttackTargetAlly(ent_id: i32, hNPC: i32);
        pub fn dota_m_CDOTA_BaseNPC_SetHasInventory(ent_id: i32, bHasInventory: i32);
        pub fn dota_m_CDOTA_BaseNPC_SetHealthBarOffsetOverride(ent_id: i32, nOffset: i32);
        pub fn dota_m_CDOTA_BaseNPC_SetHullRadius(ent_id: i32, flHullRadius: f32);
        pub fn dota_m_CDOTA_BaseNPC_SetIdleAcquire(ent_id: i32, bIdleAcquire: i32);
        pub fn dota_m_CDOTA_BaseNPC_SetInitialGoalEntity(ent_id: i32, hGoal: i32);
        pub fn dota_m_CDOTA_BaseNPC_SetInitialGoalPosition(ent_id: i32, vPosition_x: f32, vPosition_y: f32, vPosition_z: f32);
        pub fn dota_m_CDOTA_BaseNPC_SetMana(ent_id: i32, flMana: f32);
        pub fn dota_m_CDOTA_BaseNPC_SetMaxMana(ent_id: i32, flMaxMana: f32);
        pub fn dota_m_CDOTA_BaseNPC_SetMaximumGoldBounty(ent_id: i32, iGoldBountyMax: i32);
        pub fn dota_m_CDOTA_BaseNPC_SetMinimumGoldBounty(ent_id: i32, iGoldBountyMin: i32);
        pub fn dota_m_CDOTA_BaseNPC_SetModifierStackCount(ent_id: i32, pszScriptName_ptr: *const u8, pszScriptName_len: usize, hCaster: i32, nStackCount: i32);
        pub fn dota_m_CDOTA_BaseNPC_SetMoveCapability(ent_id: i32, iMoveCapabilities: i32);
        pub fn dota_m_CDOTA_BaseNPC_SetMustReachEachGoalEntity(ent_id: i32, must: i32);
        pub fn dota_m_CDOTA_BaseNPC_SetNeverMoveToClearSpace(ent_id: i32, neverMoveToClearSpace: i32);
        pub fn dota_m_CDOTA_BaseNPC_SetNightTimeVisionRange(ent_id: i32, iRange: i32);
        pub fn dota_m_CDOTA_BaseNPC_SetOrigin(ent_id: i32, vLocation_x: f32, vLocation_y: f32, vLocation_z: f32);
        pub fn dota_m_CDOTA_BaseNPC_SetOriginalModel(ent_id: i32, pszModelName_ptr: *const u8, pszModelName_len: usize);
        pub fn dota_m_CDOTA_BaseNPC_SetPhysicalArmorBaseValue(ent_id: i32, flPhysicalArmorValue: f32);
        pub fn dota_m_CDOTA_BaseNPC_SetRangedProjectileName(ent_id: i32, pProjectileName_ptr: *const u8, pProjectileName_len: usize);
        pub fn dota_m_CDOTA_BaseNPC_SetRevealRadius(ent_id: i32, revealRadius: f32);
        pub fn dota_m_CDOTA_BaseNPC_SetShouldComputeRemainingPathLength(ent_id: i32, bCompute: i32);
        pub fn dota_m_CDOTA_BaseNPC_SetShouldDoFlyHeightVisual(ent_id: i32, bShouldVisuallyFly: i32);
        pub fn dota_m_CDOTA_BaseNPC_SetStolenScepter(ent_id: i32, bStolenScepter: i32);
        pub fn dota_m_CDOTA_BaseNPC_SetUnitCanRespawn(ent_id: i32, bCanRespawn: i32);
        pub fn dota_m_CDOTA_BaseNPC_SetUnitName(ent_id: i32, pName_ptr: *const u8, pName_len: usize);
        pub fn dota_m_CDOTA_BaseNPC_ShouldIdleAcquire(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_SpeakConcept(ent_id: i32, hCriteriaTable: i32);
        pub fn dota_m_CDOTA_BaseNPC_SpendMana(ent_id: i32, flManaSpent: f32, hAbility: i32);
        pub fn dota_m_CDOTA_BaseNPC_StartGesture(ent_id: i32, nActivity: i32);
        pub fn dota_m_CDOTA_BaseNPC_StartGestureFadeWithSequenceSettings(ent_id: i32, nActivity: i32);
        pub fn dota_m_CDOTA_BaseNPC_StartGestureWithFade(ent_id: i32, nActivity: i32, fFadeIn: f32, fFadeOut: f32);
        pub fn dota_m_CDOTA_BaseNPC_StartGestureWithFadeAndPlaybackRate(ent_id: i32, nActivity: i32, fFadeIn: f32, fFadeOut: f32, flRate: f32);
        pub fn dota_m_CDOTA_BaseNPC_StartGestureWithPlaybackRate(ent_id: i32, nActivity: i32, flRate: f32);
        pub fn dota_m_CDOTA_BaseNPC_Stop(ent_id: i32);
        pub fn dota_m_CDOTA_BaseNPC_StopFacing(ent_id: i32);
        pub fn dota_m_CDOTA_BaseNPC_SwapAbilities(ent_id: i32, pAbilityName1_ptr: *const u8, pAbilityName1_len: usize, pAbilityName2_ptr: *const u8, pAbilityName2_len: usize, bEnable1: i32, bEnable2: i32);
        pub fn dota_m_CDOTA_BaseNPC_SwapItems(ent_id: i32, nSlot1: i32, nSlot2: i32);
        pub fn dota_m_CDOTA_BaseNPC_TakeItem(ent_id: i32, hItem: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_TimeUntilNextAttack(ent_id: i32) -> f32;
        pub fn dota_m_CDOTA_BaseNPC_TriggerModifierDodge(ent_id: i32, hAbility: i32, hBuff: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_TriggerSpellAbsorb(ent_id: i32, hAbility: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_TriggerSpellReflect(ent_id: i32, hAbility: i32);
        pub fn dota_m_CDOTA_BaseNPC_UnHideAbilityToSlot(ent_id: i32, pszAbilityName_ptr: *const u8, pszAbilityName_len: usize, pszReplacedAbilityName_ptr: *const u8, pszReplacedAbilityName_len: usize);
        pub fn dota_m_CDOTA_BaseNPC_UnitCanRespawn(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_WasKilledPassively(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_Building_GetInvulnCount(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_Building_SetInvulnCount(ent_id: i32, nInvulnCount: i32);
        pub fn dota_m_CDOTA_BaseNPC_Creature_AddItemDrop(ent_id: i32, hDropData: i32);
        pub fn dota_m_CDOTA_BaseNPC_Creature_CreatureLevelUp(ent_id: i32, iLevels: i32);
        pub fn dota_m_CDOTA_BaseNPC_Creature_GetDisableResistance(ent_id: i32) -> f32;
        pub fn dota_m_CDOTA_BaseNPC_Creature_GetUltimateDisableResistance(ent_id: i32) -> f32;
        pub fn dota_m_CDOTA_BaseNPC_Creature_IsChampion(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_Creature_IsReincarnating(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_Creature_RemoveAllItemDrops(ent_id: i32);
        pub fn dota_m_CDOTA_BaseNPC_Creature_SetAggroOnOwnerOnDamage(ent_id: i32, bAggro: i32);
        pub fn dota_m_CDOTA_BaseNPC_Creature_SetArmorGain(ent_id: i32, flArmorGain: f32);
        pub fn dota_m_CDOTA_BaseNPC_Creature_SetAttackTimeGain(ent_id: i32, flAttackTimeGain: f32);
        pub fn dota_m_CDOTA_BaseNPC_Creature_SetBountyGain(ent_id: i32, nBountyGain: i32);
        pub fn dota_m_CDOTA_BaseNPC_Creature_SetChampion(ent_id: i32, bIsChampion: i32);
        pub fn dota_m_CDOTA_BaseNPC_Creature_SetDamageGain(ent_id: i32, nDamageGain: i32);
        pub fn dota_m_CDOTA_BaseNPC_Creature_SetDisableResistance(ent_id: i32, flDisableResistance: f32);
        pub fn dota_m_CDOTA_BaseNPC_Creature_SetDisableResistanceGain(ent_id: i32, flDisableResistanceGain: f32);
        pub fn dota_m_CDOTA_BaseNPC_Creature_SetEconItemGroup(ent_id: i32, nGroup: i32);
        pub fn dota_m_CDOTA_BaseNPC_Creature_SetHPGain(ent_id: i32, nHPGain: i32);
        pub fn dota_m_CDOTA_BaseNPC_Creature_SetHPRegenGain(ent_id: i32, flHPRegenGain: f32);
        pub fn dota_m_CDOTA_BaseNPC_Creature_SetMagicResistanceGain(ent_id: i32, flMagicResistanceGain: f32);
        pub fn dota_m_CDOTA_BaseNPC_Creature_SetManaGain(ent_id: i32, nManaGain: i32);
        pub fn dota_m_CDOTA_BaseNPC_Creature_SetManaRegenGain(ent_id: i32, flManaRegenGain: f32);
        pub fn dota_m_CDOTA_BaseNPC_Creature_SetMoveSpeedGain(ent_id: i32, nMoveSpeedGain: i32);
        pub fn dota_m_CDOTA_BaseNPC_Creature_SetRequiresReachingEndPath(ent_id: i32, bRequiresReachingEndPath: i32);
        pub fn dota_m_CDOTA_BaseNPC_Creature_SetUltimateDisableResistance(ent_id: i32, flUltDisableResistance: f32);
        pub fn dota_m_CDOTA_BaseNPC_Creature_SetXPGain(ent_id: i32, nXPGain: i32);
        pub fn dota_m_CDOTA_BaseNPC_Hero_AddExperience(ent_id: i32, flXP: f32, nReason: i32, bApplyBotDifficultyScaling: i32, bIncrementTotal: i32, nCloneCount: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_Hero_Buyback(ent_id: i32);
        pub fn dota_m_CDOTA_BaseNPC_Hero_CalculateStatBonus(ent_id: i32, bForce: i32);
        pub fn dota_m_CDOTA_BaseNPC_Hero_CanEarnGold(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_Hero_ClearLastHitMultikill(ent_id: i32);
        pub fn dota_m_CDOTA_BaseNPC_Hero_ClearLastHitStreak(ent_id: i32);
        pub fn dota_m_CDOTA_BaseNPC_Hero_ClearStreak(ent_id: i32);
        pub fn dota_m_CDOTA_BaseNPC_Hero_GetAbilityPoints(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_Hero_GetAgility(ent_id: i32) -> f32;
        pub fn dota_m_CDOTA_BaseNPC_Hero_GetAgilityGain(ent_id: i32) -> f32;
        pub fn dota_m_CDOTA_BaseNPC_Hero_GetAssists(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_Hero_GetAttacker(ent_id: i32, nIndex: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_Hero_GetBaseAgility(ent_id: i32) -> f32;
        pub fn dota_m_CDOTA_BaseNPC_Hero_GetBaseDamageMax(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_Hero_GetBaseDamageMin(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_Hero_GetBaseIntellect(ent_id: i32) -> f32;
        pub fn dota_m_CDOTA_BaseNPC_Hero_GetBaseManaRegen(ent_id: i32) -> f32;
        pub fn dota_m_CDOTA_BaseNPC_Hero_GetBaseStrength(ent_id: i32) -> f32;
        pub fn dota_m_CDOTA_BaseNPC_Hero_GetBonusDamageFromPrimaryStat(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_Hero_GetBuybackCooldownTime(ent_id: i32) -> f32;
        pub fn dota_m_CDOTA_BaseNPC_Hero_GetBuybackCost(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_Hero_GetBuybackGoldLimitTime(ent_id: i32) -> f32;
        pub fn dota_m_CDOTA_BaseNPC_Hero_GetCurrentXP(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_Hero_GetDeathGoldCost(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_Hero_GetDeaths(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_Hero_GetDenies(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_Hero_GetGold(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_Hero_GetGoldBounty(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_Hero_GetHeroFacetID(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_Hero_GetHeroID(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_Hero_GetIncreasedAttackSpeed(ent_id: i32, bIgnoreTempAttackSpeed: i32) -> f32;
        pub fn dota_m_CDOTA_BaseNPC_Hero_GetIntellect(ent_id: i32, bSkipNoConsume: i32) -> f32;
        pub fn dota_m_CDOTA_BaseNPC_Hero_GetIntellectGain(ent_id: i32) -> f32;
        pub fn dota_m_CDOTA_BaseNPC_Hero_GetKills(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_Hero_GetLastHits(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_Hero_GetMostRecentDamageTime(ent_id: i32) -> f32;
        pub fn dota_m_CDOTA_BaseNPC_Hero_GetMultipleKillCount(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_Hero_GetNumAttackers(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_Hero_GetNumItemsInInventory(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_Hero_GetNumItemsInStash(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_Hero_GetPhysicalArmorBaseValue(ent_id: i32) -> f32;
        pub fn dota_m_CDOTA_BaseNPC_Hero_GetPlayerID(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_Hero_GetPrimaryAttribute(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_Hero_GetPrimaryStatValue(ent_id: i32) -> f32;
        pub fn dota_m_CDOTA_BaseNPC_Hero_GetReplicatingOtherHero(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_Hero_GetRespawnTime(ent_id: i32) -> f32;
        pub fn dota_m_CDOTA_BaseNPC_Hero_GetRespawnsDisabled(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_Hero_GetStreak(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_Hero_GetStrength(ent_id: i32) -> f32;
        pub fn dota_m_CDOTA_BaseNPC_Hero_GetStrengthGain(ent_id: i32) -> f32;
        pub fn dota_m_CDOTA_BaseNPC_Hero_GetTimeUntilRespawn(ent_id: i32) -> f32;
        pub fn dota_m_CDOTA_BaseNPC_Hero_GetTogglableWearable(ent_id: i32, nSlotType: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_Hero_HasAnyAvailableInventorySpace(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_Hero_HasFlyingVision(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_Hero_HasOwnerAbandoned(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_Hero_HasRoomForItem(ent_id: i32, pItemName_ptr: *const u8, pItemName_len: usize, bIncludeStashCombines: i32, bAllowSelling: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_Hero_HeroLevelUp(ent_id: i32, bPlayEffects: i32);
        pub fn dota_m_CDOTA_BaseNPC_Hero_IncrementAssists(ent_id: i32, iKillerID: i32);
        pub fn dota_m_CDOTA_BaseNPC_Hero_IncrementDeaths(ent_id: i32, iKillerID: i32);
        pub fn dota_m_CDOTA_BaseNPC_Hero_IncrementDenies(ent_id: i32);
        pub fn dota_m_CDOTA_BaseNPC_Hero_IncrementKills(ent_id: i32, iVictimID: i32);
        pub fn dota_m_CDOTA_BaseNPC_Hero_IncrementLastHitMultikill(ent_id: i32);
        pub fn dota_m_CDOTA_BaseNPC_Hero_IncrementLastHitStreak(ent_id: i32);
        pub fn dota_m_CDOTA_BaseNPC_Hero_IncrementLastHits(ent_id: i32);
        pub fn dota_m_CDOTA_BaseNPC_Hero_IncrementNearbyCreepDeaths(ent_id: i32);
        pub fn dota_m_CDOTA_BaseNPC_Hero_IncrementStreak(ent_id: i32);
        pub fn dota_m_CDOTA_BaseNPC_Hero_IsBuybackDisabledByDevilsBargain(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_Hero_IsReincarnating(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_Hero_IsStashEnabled(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_Hero_KilledHero(ent_id: i32, hHero: i32, hInflictor: i32);
        pub fn dota_m_CDOTA_BaseNPC_Hero_ModifyAgility(ent_id: i32, flNewAgility: f32);
        pub fn dota_m_CDOTA_BaseNPC_Hero_ModifyGold(ent_id: i32, iGoldChange: i32, bReliable: i32, iReason: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_Hero_ModifyGoldFiltered(ent_id: i32, iGoldChange: i32, bReliabe: i32, iReason: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_Hero_ModifyIntellect(ent_id: i32, flNewIntellect: f32);
        pub fn dota_m_CDOTA_BaseNPC_Hero_ModifyStrength(ent_id: i32, flNewStrength: f32);
        pub fn dota_m_CDOTA_BaseNPC_Hero_PerformTaunt(ent_id: i32);
        pub fn dota_m_CDOTA_BaseNPC_Hero_RecordLastHit(ent_id: i32);
        pub fn dota_m_CDOTA_BaseNPC_Hero_RespawnHero(ent_id: i32, bBuyBack: i32, bRespawnPenalty: i32);
        pub fn dota_m_CDOTA_BaseNPC_Hero_SetAbilityPoints(ent_id: i32, iPoints: i32);
        pub fn dota_m_CDOTA_BaseNPC_Hero_SetBaseAgility(ent_id: i32, flAgility: f32);
        pub fn dota_m_CDOTA_BaseNPC_Hero_SetBaseIntellect(ent_id: i32, flIntellect: f32);
        pub fn dota_m_CDOTA_BaseNPC_Hero_SetBaseStrength(ent_id: i32, flStrength: f32);
        pub fn dota_m_CDOTA_BaseNPC_Hero_SetBotDifficulty(ent_id: i32, nDifficulty: i32);
        pub fn dota_m_CDOTA_BaseNPC_Hero_SetBuyBackDisabledByDevilsBargain(ent_id: i32, bBuybackDisabled: i32);
        pub fn dota_m_CDOTA_BaseNPC_Hero_SetBuybackCooldownTime(ent_id: i32, flTime: f32);
        pub fn dota_m_CDOTA_BaseNPC_Hero_SetBuybackGoldLimitTime(ent_id: i32, flTime: f32);
        pub fn dota_m_CDOTA_BaseNPC_Hero_SetCustomDeathXP(ent_id: i32, iValue: i32);
        pub fn dota_m_CDOTA_BaseNPC_Hero_SetGold(ent_id: i32, iGold: i32, bReliable: i32);
        pub fn dota_m_CDOTA_BaseNPC_Hero_SetPlayerID(ent_id: i32, iPlayerID: i32);
        pub fn dota_m_CDOTA_BaseNPC_Hero_SetPrimaryAttribute(ent_id: i32, nPrimaryAttribute: i32);
        pub fn dota_m_CDOTA_BaseNPC_Hero_SetRespawnPosition(ent_id: i32, vOrigin_x: f32, vOrigin_y: f32, vOrigin_z: f32);
        pub fn dota_m_CDOTA_BaseNPC_Hero_SetRespawnsDisabled(ent_id: i32, bDisableRespawns: i32);
        pub fn dota_m_CDOTA_BaseNPC_Hero_SetStashEnabled(ent_id: i32, bEnabled: i32);
        pub fn dota_m_CDOTA_BaseNPC_Hero_SetTimeUntilRespawn(ent_id: i32, time: f32);
        pub fn dota_m_CDOTA_BaseNPC_Hero_ShouldDoFlyHeightVisual(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_Hero_SpendGold(ent_id: i32, iCost: i32, iReason: i32);
        pub fn dota_m_CDOTA_BaseNPC_Hero_UpgradeAbility(ent_id: i32, hAbility: i32);
        pub fn dota_m_CDOTA_BaseNPC_Hero_WillReincarnate(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_Shop_GetShopType(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_BaseNPC_Shop_SetShopType(ent_id: i32, eShopType: i32);
        pub fn dota_m_CDOTA_BaseNPC_Trap_Ward_SetAnimation(ent_id: i32, pAnimation_ptr: *const u8, pAnimation_len: usize);
        pub fn dota_m_CDOTA_BaseNPC_Watch_Tower_SetInteractAbilityName(ent_id: i32, pszInteractAbilityName_ptr: *const u8, pszInteractAbilityName_len: usize);
        pub fn dota_m_CDOTA_Buff_AddParticle(ent_id: i32, i: i32, bDestroyImmediately: i32, bStatusEffect: i32, iPriority: i32, bHeroEffect: i32, bOverheadEffect: i32);
        pub fn dota_m_CDOTA_Buff_CheckStateToTable(ent_id: i32, table: i32);
        pub fn dota_m_CDOTA_Buff_DecrementStackCount(ent_id: i32);
        pub fn dota_m_CDOTA_Buff_Destroy(ent_id: i32);
        pub fn dota_m_CDOTA_Buff_DestroyOnExpire(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_Buff_ForceRefresh(ent_id: i32);
        pub fn dota_m_CDOTA_Buff_GetAbility(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_Buff_GetAuraDuration(ent_id: i32) -> f32;
        pub fn dota_m_CDOTA_Buff_GetAuraOwner(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_Buff_GetCaster(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_Buff_GetCreationTime(ent_id: i32) -> f32;
        pub fn dota_m_CDOTA_Buff_GetDieTime(ent_id: i32) -> f32;
        pub fn dota_m_CDOTA_Buff_GetDuration(ent_id: i32) -> f32;
        pub fn dota_m_CDOTA_Buff_GetElapsedTime(ent_id: i32) -> f32;
        pub fn dota_m_CDOTA_Buff_GetLastAppliedTime(ent_id: i32) -> f32;
        pub fn dota_m_CDOTA_Buff_GetParent(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_Buff_GetRemainingTime(ent_id: i32) -> f32;
        pub fn dota_m_CDOTA_Buff_GetSerialNumber(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_Buff_GetStackCount(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_Buff_HasFunction(ent_id: i32, iFunction: i32) -> i32;
        pub fn dota_m_CDOTA_Buff_IncrementStackCount(ent_id: i32);
        pub fn dota_m_CDOTA_Buff_IsDebuff(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_Buff_IsHexDebuff(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_Buff_IsStunDebuff(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_Buff_SendBuffRefreshToClients(ent_id: i32);
        pub fn dota_m_CDOTA_Buff_SetDuration(ent_id: i32, flDuration: f32, bInformClient: i32);
        pub fn dota_m_CDOTA_Buff_SetOverheadEffectOffset(ent_id: i32, flOffset: f32) -> i32;
        pub fn dota_m_CDOTA_Buff_SetStackCount(ent_id: i32, iCount: i32);
        pub fn dota_m_CDOTA_Buff_StartIntervalThink(ent_id: i32, flInterval: f32);
        pub fn dota_m_CDOTA_CustomUIManager_DynamicHud_Create(ent_id: i32, PlayerID_t_PlayerID____1_means_everyone__: i32, string_ElementID____should_be_unique____ptr: *const u8, string_ElementID____should_be_unique____len: usize, string_LayoutFileName_ptr: *const u8, string_LayoutFileName_len: usize, table_DialogVariables____can_be_nil___: i32);
        pub fn dota_m_CDOTA_CustomUIManager_DynamicHud_Destroy(ent_id: i32, PlayerID_t_PlayerID____1_means_everyone__: i32, string_ElementID_ptr: *const u8, string_ElementID_len: usize);
        pub fn dota_m_CDOTA_CustomUIManager_DynamicHud_SetDialogVariables(ent_id: i32, PlayerID_t_PlayerID____1_means_everyone__: i32, string_ElementID_ptr: *const u8, string_ElementID_len: usize, table_DialogVariables: i32);
        pub fn dota_m_CDOTA_CustomUIManager_DynamicHud_SetVisible(ent_id: i32, PlayerID_t_PlayerID____1_means_everyone__: i32, string_ElementID_ptr: *const u8, string_ElementID_len: usize, bool_Visible: i32);
        pub fn dota_m_CDOTA_Item_CanBeUsedOutOfInventory(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_Item_GetContainer(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_Item_GetCost(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_Item_GetCurrentCharges(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_Item_GetInitialCharges(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_Item_GetItemSlot(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_Item_GetItemState(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_Item_GetParent(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_Item_GetPurchaseTime(ent_id: i32) -> f32;
        pub fn dota_m_CDOTA_Item_GetPurchaser(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_Item_GetSecondaryCharges(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_Item_GetShareability(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_Item_GetValuelessCharges(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_Item_IsActiveNeutral(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_Item_IsAlertableItem(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_Item_IsCastOnPickup(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_Item_IsCombinable(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_Item_IsCombineLocked(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_Item_IsDisassemblable(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_Item_IsDroppable(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_Item_IsInBackpack(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_Item_IsInStash(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_Item_IsItem(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_Item_IsKillable(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_Item_IsMuted(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_Item_IsPermanent(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_Item_IsPurchasable(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_Item_IsRecipe(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_Item_IsRecipeGenerated(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_Item_IsSellable(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_Item_IsStackable(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_Item_LaunchLoot(ent_id: i32, bAutoUse: i32, flHeight: f32, flDuration: f32, vEndPoint_x: f32, vEndPoint_y: f32, vEndPoint_z: f32, hTeleportOwner: i32);
        pub fn dota_m_CDOTA_Item_LaunchLootInitialHeight(ent_id: i32, bAutoUse: i32, flInitialHeight: f32, flLaunchHeight: f32, flDuration: f32, vEndPoint_x: f32, vEndPoint_y: f32, vEndPoint_z: f32);
        pub fn dota_m_CDOTA_Item_LaunchLootRequiredHeight(ent_id: i32, bAutoUse: i32, flRequiredHeight: f32, flHeight: f32, flDuration: f32, vEndPoint_x: f32, vEndPoint_y: f32, vEndPoint_z: f32);
        pub fn dota_m_CDOTA_Item_ModifyNumValuelessCharges(ent_id: i32, iCharges: i32);
        pub fn dota_m_CDOTA_Item_OnEquip(ent_id: i32);
        pub fn dota_m_CDOTA_Item_OnUnequip(ent_id: i32);
        pub fn dota_m_CDOTA_Item_RequiresCharges(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_Item_SetCanBeUsedOutOfInventory(ent_id: i32, bValue: i32);
        pub fn dota_m_CDOTA_Item_SetCastOnPickup(ent_id: i32, bCastOnPickUp: i32);
        pub fn dota_m_CDOTA_Item_SetCombineLocked(ent_id: i32, bCombineLocked: i32);
        pub fn dota_m_CDOTA_Item_SetCurrentCharges(ent_id: i32, iCharges: i32);
        pub fn dota_m_CDOTA_Item_SetDroppable(ent_id: i32, bDroppable: i32);
        pub fn dota_m_CDOTA_Item_SetItemState(ent_id: i32, iState: i32);
        pub fn dota_m_CDOTA_Item_SetOnlyPlayerHeroPickup(ent_id: i32, bOnlyPlayerHero: i32);
        pub fn dota_m_CDOTA_Item_SetPurchaseTime(ent_id: i32, flTime: f32);
        pub fn dota_m_CDOTA_Item_SetPurchaser(ent_id: i32, hPurchaser: i32);
        pub fn dota_m_CDOTA_Item_SetSecondaryCharges(ent_id: i32, iCharges: i32);
        pub fn dota_m_CDOTA_Item_SetSellable(ent_id: i32, bSellable: i32);
        pub fn dota_m_CDOTA_Item_SetShareability(ent_id: i32, iShareability: i32);
        pub fn dota_m_CDOTA_Item_SetStacksWithOtherOwners(ent_id: i32, bStacksWithOtherOwners: i32);
        pub fn dota_m_CDOTA_Item_SpendCharge(ent_id: i32, flDelayRemove: f32);
        pub fn dota_m_CDOTA_Item_StacksWithOtherOwners(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_Item_Think(ent_id: i32);
        pub fn dota_m_CDOTA_Item_BagOfGold_SetLifeTime(ent_id: i32, flTime: f32);
        pub fn dota_m_CDOTA_Item_DarkCarnival_XP_Pickup_SetLifeTime(ent_id: i32, flTime: f32);
        pub fn dota_m_CDOTA_Item_DataDriven_ApplyDataDrivenModifier(ent_id: i32, hCaster: i32, hTarget: i32, pszModifierName_ptr: *const u8, pszModifierName_len: usize, hModifierTable: i32);
        pub fn dota_m_CDOTA_Item_DataDriven_ApplyDataDrivenThinker(ent_id: i32, hCaster: i32, vLocation_x: f32, vLocation_y: f32, vLocation_z: f32, pszModifierName_ptr: *const u8, pszModifierName_len: usize, hModifierTable: i32) -> i32;
        pub fn dota_m_CDOTA_Item_EmptyBottle_ClearStoredRune(ent_id: i32);
        pub fn dota_m_CDOTA_Item_EmptyBottle_OnRune(ent_id: i32, iRuneType: i32) -> i32;
        pub fn dota_m_CDOTA_Item_EmptyBottle_SetStoredRune(ent_id: i32, iRuneType: i32);
        pub fn dota_m_CDOTA_Item_Lua_CanUnitPickUp(ent_id: i32, hUnit: i32) -> i32;
        pub fn dota_m_CDOTA_Item_Lua_CastFilterResult(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_Item_Lua_CastFilterResultLocation(ent_id: i32, vLocation_x: f32, vLocation_y: f32, vLocation_z: f32) -> i32;
        pub fn dota_m_CDOTA_Item_Lua_CastFilterResultTarget(ent_id: i32, hTarget: i32) -> i32;
        pub fn dota_m_CDOTA_Item_Lua_GetBehavior(ent_id: i32) -> f32;
        pub fn dota_m_CDOTA_Item_Lua_GetCastRange(ent_id: i32, vLocation_x: f32, vLocation_y: f32, vLocation_z: f32, hTarget: i32) -> i32;
        pub fn dota_m_CDOTA_Item_Lua_GetChannelStartTime(ent_id: i32) -> f32;
        pub fn dota_m_CDOTA_Item_Lua_GetChannelTime(ent_id: i32) -> f32;
        pub fn dota_m_CDOTA_Item_Lua_GetChannelledHealthCostPerSecond(ent_id: i32, iLevel: i32) -> i32;
        pub fn dota_m_CDOTA_Item_Lua_GetChannelledManaCostPerSecond(ent_id: i32, iLevel: i32) -> i32;
        pub fn dota_m_CDOTA_Item_Lua_GetConceptRecipientType(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_Item_Lua_GetCooldown(ent_id: i32, iLevel: i32) -> f32;
        pub fn dota_m_CDOTA_Item_Lua_GetEffectiveCastRange(ent_id: i32, vLocation_x: f32, vLocation_y: f32, vLocation_z: f32, hTarget: i32) -> i32;
        pub fn dota_m_CDOTA_Item_Lua_GetGoldCost(ent_id: i32, iLevel: i32) -> i32;
        pub fn dota_m_CDOTA_Item_Lua_GetHealthCost(ent_id: i32, iLevel: i32) -> i32;
        pub fn dota_m_CDOTA_Item_Lua_GetManaCost(ent_id: i32, iLevel: i32) -> i32;
        pub fn dota_m_CDOTA_Item_Lua_GetPlaybackRateOverride(ent_id: i32) -> f32;
        pub fn dota_m_CDOTA_Item_Lua_IsHiddenAbilityCastable(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_Item_Lua_IsHiddenWhenStolen(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_Item_Lua_IsMuted(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_Item_Lua_IsRefreshable(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_Item_Lua_IsStealable(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_Item_Lua_OnAbilityPhaseInterrupted(ent_id: i32);
        pub fn dota_m_CDOTA_Item_Lua_OnAbilityPhaseStart(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_Item_Lua_OnChannelFinish(ent_id: i32, bInterrupted: i32);
        pub fn dota_m_CDOTA_Item_Lua_OnChannelThink(ent_id: i32, flInterval: f32);
        pub fn dota_m_CDOTA_Item_Lua_OnChargeCountChanged(ent_id: i32, bSpent: i32);
        pub fn dota_m_CDOTA_Item_Lua_OnHeroCalculateStatBonus(ent_id: i32);
        pub fn dota_m_CDOTA_Item_Lua_OnHeroDiedNearby(ent_id: i32, unit: i32, attacker: i32, table: i32);
        pub fn dota_m_CDOTA_Item_Lua_OnHeroLevelUp(ent_id: i32);
        pub fn dota_m_CDOTA_Item_Lua_OnInventoryContentsChanged(ent_id: i32);
        pub fn dota_m_CDOTA_Item_Lua_OnItemEquipped(ent_id: i32, hItem: i32);
        pub fn dota_m_CDOTA_Item_Lua_OnOtherAbilityUpgraded(ent_id: i32);
        pub fn dota_m_CDOTA_Item_Lua_OnOwnerDied(ent_id: i32);
        pub fn dota_m_CDOTA_Item_Lua_OnOwnerSpawned(ent_id: i32);
        pub fn dota_m_CDOTA_Item_Lua_OnProjectileHit(ent_id: i32, hTarget: i32, vLocation_x: f32, vLocation_y: f32, vLocation_z: f32) -> i32;
        pub fn dota_m_CDOTA_Item_Lua_OnProjectileThink(ent_id: i32, vLocation_x: f32, vLocation_y: f32, vLocation_z: f32);
        pub fn dota_m_CDOTA_Item_Lua_OnSpellStart(ent_id: i32);
        pub fn dota_m_CDOTA_Item_Lua_OnStolen(ent_id: i32, hSourceAbility: i32);
        pub fn dota_m_CDOTA_Item_Lua_OnToggle(ent_id: i32);
        pub fn dota_m_CDOTA_Item_Lua_OnUnStolen(ent_id: i32);
        pub fn dota_m_CDOTA_Item_Lua_OnUpgrade(ent_id: i32);
        pub fn dota_m_CDOTA_Item_Lua_ProcsMagicStick(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_Item_Lua_RefreshAbilityValues(ent_id: i32);
        pub fn dota_m_CDOTA_Item_Lua_SpeakTrigger(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_Item_Physical_GetContainedItem(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_Item_Physical_GetCreationTime(ent_id: i32) -> f32;
        pub fn dota_m_CDOTA_Item_Physical_IsLoot(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_Item_Physical_SetContainedItem(ent_id: i32, hItem: i32);
        pub fn dota_m_CDOTA_Item_Physical_SetIsLoot(ent_id: i32, bIsLoot: i32);
        pub fn dota_m_CDOTA_MapTree_CutDown(ent_id: i32, nTeamNumberKnownTo: i32);
        pub fn dota_m_CDOTA_MapTree_CutDownRegrowAfter(ent_id: i32, flRegrowAfter: f32, nTeamNumberKnownTo: i32);
        pub fn dota_m_CDOTA_MapTree_GrowBack(ent_id: i32);
        pub fn dota_m_CDOTA_MapTree_IsStanding(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_Modifier_Lua_AllowIllusionDuplicate(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_Modifier_Lua_CanParentBeAutoAttacked(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_Modifier_Lua_DestroyOnExpire(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_Modifier_Lua_GetAttributes(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_Modifier_Lua_GetAuraDuration(ent_id: i32) -> f32;
        pub fn dota_m_CDOTA_Modifier_Lua_GetAuraEntityReject(ent_id: i32, hEntity: i32) -> i32;
        pub fn dota_m_CDOTA_Modifier_Lua_GetAuraRadius(ent_id: i32) -> f32;
        pub fn dota_m_CDOTA_Modifier_Lua_GetAuraSearchFlags(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_Modifier_Lua_GetAuraSearchTeam(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_Modifier_Lua_GetAuraSearchType(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_Modifier_Lua_GetCritDamage(ent_id: i32) -> f32;
        pub fn dota_m_CDOTA_Modifier_Lua_GetEffectAttachType(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_Modifier_Lua_GetPriority(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_Modifier_Lua_HeroEffectPriority(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_Modifier_Lua_IsAura(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_Modifier_Lua_IsAuraActiveOnDeath(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_Modifier_Lua_IsDebuff(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_Modifier_Lua_IsHidden(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_Modifier_Lua_IsPermanent(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_Modifier_Lua_IsPurgable(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_Modifier_Lua_IsPurgeException(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_Modifier_Lua_IsStunDebuff(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_Modifier_Lua_OnCreated(ent_id: i32, table: i32);
        pub fn dota_m_CDOTA_Modifier_Lua_OnDestroy(ent_id: i32);
        pub fn dota_m_CDOTA_Modifier_Lua_OnIntervalThink(ent_id: i32);
        pub fn dota_m_CDOTA_Modifier_Lua_OnRefresh(ent_id: i32, table: i32);
        pub fn dota_m_CDOTA_Modifier_Lua_OnRemoved(ent_id: i32, bDeath: i32);
        pub fn dota_m_CDOTA_Modifier_Lua_OnStackCountChanged(ent_id: i32, iStackCount: i32);
        pub fn dota_m_CDOTA_Modifier_Lua_PiercesDebuffImmunity(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_Modifier_Lua_RemoveOnDeath(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_Modifier_Lua_SetHasCustomTransmitterData(ent_id: i32, bHasCustomData: i32);
        pub fn dota_m_CDOTA_Modifier_Lua_ShouldUseOverheadOffset(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_Modifier_Lua_StatusEffectPriority(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_Modifier_Lua_Horizontal_Motion_ApplyHorizontalMotionController(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_Modifier_Lua_Horizontal_Motion_GetPriority(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_Modifier_Lua_Horizontal_Motion_OnHorizontalMotionInterrupted(ent_id: i32);
        pub fn dota_m_CDOTA_Modifier_Lua_Horizontal_Motion_SetPriority(ent_id: i32, nMotionPriority: i32);
        pub fn dota_m_CDOTA_Modifier_Lua_Horizontal_Motion_UpdateHorizontalMotion(ent_id: i32, me: i32, dt: f32);
        pub fn dota_m_CDOTA_Modifier_Lua_Motion_Both_ApplyHorizontalMotionController(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_Modifier_Lua_Motion_Both_ApplyVerticalMotionController(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_Modifier_Lua_Motion_Both_GetPriority(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_Modifier_Lua_Motion_Both_OnHorizontalMotionInterrupted(ent_id: i32);
        pub fn dota_m_CDOTA_Modifier_Lua_Motion_Both_OnVerticalMotionInterrupted(ent_id: i32);
        pub fn dota_m_CDOTA_Modifier_Lua_Motion_Both_SetPriority(ent_id: i32, nMotionPriority: i32);
        pub fn dota_m_CDOTA_Modifier_Lua_Motion_Both_UpdateHorizontalMotion(ent_id: i32, me: i32, dt: f32);
        pub fn dota_m_CDOTA_Modifier_Lua_Motion_Both_UpdateVerticalMotion(ent_id: i32, me: i32, dt: f32);
        pub fn dota_m_CDOTA_Modifier_Lua_Vertical_Motion_ApplyVerticalMotionController(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_Modifier_Lua_Vertical_Motion_GetMotionPriority(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_Modifier_Lua_Vertical_Motion_OnVerticalMotionInterrupted(ent_id: i32);
        pub fn dota_m_CDOTA_Modifier_Lua_Vertical_Motion_SetMotionPriority(ent_id: i32, nMotionPriority: i32);
        pub fn dota_m_CDOTA_Modifier_Lua_Vertical_Motion_UpdateVerticalMotion(ent_id: i32, me: i32, dt: f32);
        pub fn dota_m_CDOTA_NeutralSpawner_CreatePendingUnits(ent_id: i32);
        pub fn dota_m_CDOTA_NeutralSpawner_SelectSpawnType(ent_id: i32);
        pub fn dota_m_CDOTA_NeutralSpawner_SpawnNextBatch(ent_id: i32, bIgnoreBlockers: i32);
        pub fn dota_m_CDOTA_PlayerResource_AddAegisPickup(ent_id: i32, iPlayerID: i32);
        pub fn dota_m_CDOTA_PlayerResource_AddCandyEvent(ent_id: i32, iPlayerID: i32, nReason: i32);
        pub fn dota_m_CDOTA_PlayerResource_AddClaimedFarm(ent_id: i32, iPlayerID: i32, flFarmValue: f32, bEarnedValue: i32);
        pub fn dota_m_CDOTA_PlayerResource_AddGoldSpentOnSupport(ent_id: i32, iPlayerID: i32, iCost: i32);
        pub fn dota_m_CDOTA_PlayerResource_AddNeutralItemToStash(ent_id: i32, iPlayerID: i32, nTeamNumber: i32, hItem: i32);
        pub fn dota_m_CDOTA_PlayerResource_AddRunePickup(ent_id: i32, iPlayerID: i32, nRunes: i32);
        pub fn dota_m_CDOTA_PlayerResource_AreUnitsSharedWithPlayerID(ent_id: i32, nUnitOwnerPlayerID: i32, nOtherPlayerID: i32) -> i32;
        pub fn dota_m_CDOTA_PlayerResource_CanRepick(ent_id: i32, iPlayerID: i32) -> i32;
        pub fn dota_m_CDOTA_PlayerResource_ClearKillsMatrix(ent_id: i32, iPlayerID: i32);
        pub fn dota_m_CDOTA_PlayerResource_ClearLastHitMultikill(ent_id: i32, iPlayerID: i32);
        pub fn dota_m_CDOTA_PlayerResource_ClearLastHitStreak(ent_id: i32, iPlayerID: i32);
        pub fn dota_m_CDOTA_PlayerResource_ClearPlayer(ent_id: i32, iPlayerID: i32);
        pub fn dota_m_CDOTA_PlayerResource_ClearRawPlayerDamageMatrix(ent_id: i32, iPlayerID: i32);
        pub fn dota_m_CDOTA_PlayerResource_ClearStreak(ent_id: i32, iPlayerID: i32);
        pub fn dota_m_CDOTA_PlayerResource_GetAegisPickups(ent_id: i32, iPlayerID: i32) -> i32;
        pub fn dota_m_CDOTA_PlayerResource_GetAssists(ent_id: i32, iPlayerID: i32) -> i32;
        pub fn dota_m_CDOTA_PlayerResource_GetBroadcasterChannel(ent_id: i32, iPlayerID: i32) -> i32;
        pub fn dota_m_CDOTA_PlayerResource_GetBroadcasterChannelSlot(ent_id: i32, iPlayerID: i32) -> i32;
        pub fn dota_m_CDOTA_PlayerResource_GetClaimedDenies(ent_id: i32, iPlayerID: i32) -> i32;
        pub fn dota_m_CDOTA_PlayerResource_GetClaimedFarm(ent_id: i32, iPlayerID: i32, bOnlyEarned: i32) -> f32;
        pub fn dota_m_CDOTA_PlayerResource_GetClaimedMisses(ent_id: i32, iPlayerID: i32) -> i32;
        pub fn dota_m_CDOTA_PlayerResource_GetCreepDamageTaken(ent_id: i32, iPlayerID: i32, bTotal: i32) -> f32;
        pub fn dota_m_CDOTA_PlayerResource_GetCustomBuybackCooldown(ent_id: i32, iPlayerID: i32) -> f32;
        pub fn dota_m_CDOTA_PlayerResource_GetCustomBuybackCost(ent_id: i32, iPlayerID: i32) -> i32;
        pub fn dota_m_CDOTA_PlayerResource_GetCustomTeamAssignment(ent_id: i32, iPlayerID: i32) -> i32;
        pub fn dota_m_CDOTA_PlayerResource_GetDamageDoneToHero(ent_id: i32, iPlayerID: i32, iVictimID: i32) -> f32;
        pub fn dota_m_CDOTA_PlayerResource_GetDeaths(ent_id: i32, iPlayerID: i32) -> i32;
        pub fn dota_m_CDOTA_PlayerResource_GetDenies(ent_id: i32, iPlayerID: i32) -> i32;
        pub fn dota_m_CDOTA_PlayerResource_GetEventGameUpgrades(ent_id: i32, nPlayerID: i32) -> i32;
        pub fn dota_m_CDOTA_PlayerResource_GetEventPointsForPlayerID(ent_id: i32, nPlayerID: i32) -> i32;
        pub fn dota_m_CDOTA_PlayerResource_GetEventPremiumPoints(ent_id: i32, nPlayerID: i32) -> i32;
        pub fn dota_m_CDOTA_PlayerResource_GetGold(ent_id: i32, iPlayerID: i32) -> i32;
        pub fn dota_m_CDOTA_PlayerResource_GetGoldLostToDeath(ent_id: i32, iPlayerID: i32) -> i32;
        pub fn dota_m_CDOTA_PlayerResource_GetGoldPerMin(ent_id: i32, iPlayerID: i32) -> f32;
        pub fn dota_m_CDOTA_PlayerResource_GetGoldSpentOnBuybacks(ent_id: i32, iPlayerID: i32) -> i32;
        pub fn dota_m_CDOTA_PlayerResource_GetGoldSpentOnConsumables(ent_id: i32, iPlayerID: i32) -> i32;
        pub fn dota_m_CDOTA_PlayerResource_GetGoldSpentOnItems(ent_id: i32, iPlayerID: i32) -> i32;
        pub fn dota_m_CDOTA_PlayerResource_GetGoldSpentOnSupport(ent_id: i32, iPlayerID: i32) -> i32;
        pub fn dota_m_CDOTA_PlayerResource_GetHealing(ent_id: i32, iPlayerID: i32) -> f32;
        pub fn dota_m_CDOTA_PlayerResource_GetHeroDamageTaken(ent_id: i32, iPlayerID: i32, bTotal: i32) -> f32;
        pub fn dota_m_CDOTA_PlayerResource_GetKills(ent_id: i32, iPlayerID: i32) -> i32;
        pub fn dota_m_CDOTA_PlayerResource_GetKillsDoneToHero(ent_id: i32, iPlayerID: i32, iVictimID: i32) -> i32;
        pub fn dota_m_CDOTA_PlayerResource_GetLabyrinthEventGameHeroUnlocks(ent_id: i32, nPlayerID: i32) -> i32;
        pub fn dota_m_CDOTA_PlayerResource_GetLastHitMultikill(ent_id: i32, iPlayerID: i32) -> i32;
        pub fn dota_m_CDOTA_PlayerResource_GetLastHitStreak(ent_id: i32, iPlayerID: i32) -> i32;
        pub fn dota_m_CDOTA_PlayerResource_GetLastHits(ent_id: i32, iPlayerID: i32) -> i32;
        pub fn dota_m_CDOTA_PlayerResource_GetLevel(ent_id: i32, iPlayerID: i32) -> i32;
        pub fn dota_m_CDOTA_PlayerResource_GetMisses(ent_id: i32, iPlayerID: i32) -> i32;
        pub fn dota_m_CDOTA_PlayerResource_GetNearbyCreepDeaths(ent_id: i32, iPlayerID: i32) -> i32;
        pub fn dota_m_CDOTA_PlayerResource_GetNetWorth(ent_id: i32, iPlayerID: i32) -> i32;
        pub fn dota_m_CDOTA_PlayerResource_GetNetworkedEventActionClaimCount(ent_id: i32, nPlayerID: i32, nEventID: i32, unActionID: i32) -> i32;
        pub fn dota_m_CDOTA_PlayerResource_GetNetworkedEventActionClaimCountByName(ent_id: i32, nPlayerID: i32, nEventID: i32, pActionName_ptr: *const u8, pActionName_len: usize) -> i32;
        pub fn dota_m_CDOTA_PlayerResource_GetNthCourierForTeam(ent_id: i32, nCourierIndex: i32, nTeamNumber: i32) -> i32;
        pub fn dota_m_CDOTA_PlayerResource_GetNthPlayerIDOnTeam(ent_id: i32, iTeamNumber: i32, iNthPlayer: i32) -> i32;
        pub fn dota_m_CDOTA_PlayerResource_GetNumConnectedHumanPlayers(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_PlayerResource_GetNumConsumablesPurchased(ent_id: i32, iPlayerID: i32) -> i32;
        pub fn dota_m_CDOTA_PlayerResource_GetNumCouriersForTeam(ent_id: i32, nTeamNumber: i32) -> i32;
        pub fn dota_m_CDOTA_PlayerResource_GetNumItemsPurchased(ent_id: i32, iPlayerID: i32) -> i32;
        pub fn dota_m_CDOTA_PlayerResource_GetPlayer(ent_id: i32, iPlayerID: i32) -> i32;
        pub fn dota_m_CDOTA_PlayerResource_GetPlayerCount(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_PlayerResource_GetPlayerCountForTeam(ent_id: i32, iTeam: i32) -> i32;
        pub fn dota_m_CDOTA_PlayerResource_GetPlayerLoadedCompletely(ent_id: i32, iPlayerID: i32) -> i32;
        pub fn dota_m_CDOTA_PlayerResource_GetPreferredCourierForPlayer(ent_id: i32, nPlayerId: i32) -> i32;
        pub fn dota_m_CDOTA_PlayerResource_GetRawPlayerDamage(ent_id: i32, iPlayerID: i32) -> f32;
        pub fn dota_m_CDOTA_PlayerResource_GetReliableGold(ent_id: i32, iPlayerID: i32) -> i32;
        pub fn dota_m_CDOTA_PlayerResource_GetRespawnSeconds(ent_id: i32, iPlayerID: i32) -> i32;
        pub fn dota_m_CDOTA_PlayerResource_GetRoshanKills(ent_id: i32, iPlayerID: i32) -> i32;
        pub fn dota_m_CDOTA_PlayerResource_GetRunePickups(ent_id: i32, iPlayerID: i32) -> i32;
        pub fn dota_m_CDOTA_PlayerResource_GetSelectedHeroEntity(ent_id: i32, iPlayerID: i32) -> i32;
        pub fn dota_m_CDOTA_PlayerResource_GetSelectedHeroID(ent_id: i32, iPlayerID: i32) -> i32;
        pub fn dota_m_CDOTA_PlayerResource_GetSteamAccountID(ent_id: i32, iPlayerID: i32) -> i32;
        pub fn dota_m_CDOTA_PlayerResource_GetStreak(ent_id: i32, iPlayerID: i32) -> i32;
        pub fn dota_m_CDOTA_PlayerResource_GetStuns(ent_id: i32, iPlayerID: i32) -> f32;
        pub fn dota_m_CDOTA_PlayerResource_GetTeam(ent_id: i32, iPlayerID: i32) -> i32;
        pub fn dota_m_CDOTA_PlayerResource_GetTeamKills(ent_id: i32, iTeam: i32) -> i32;
        pub fn dota_m_CDOTA_PlayerResource_GetTeamPlayerCount(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_PlayerResource_GetTimeOfLastConsumablePurchase(ent_id: i32, iPlayerID: i32) -> f32;
        pub fn dota_m_CDOTA_PlayerResource_GetTimeOfLastDeath(ent_id: i32, iPlayerID: i32) -> f32;
        pub fn dota_m_CDOTA_PlayerResource_GetTimeOfLastItemPurchase(ent_id: i32, iPlayerID: i32) -> f32;
        pub fn dota_m_CDOTA_PlayerResource_GetTotalEarnedGold(ent_id: i32, iPlayerID: i32) -> i32;
        pub fn dota_m_CDOTA_PlayerResource_GetTotalEarnedXP(ent_id: i32, iPlayerID: i32) -> i32;
        pub fn dota_m_CDOTA_PlayerResource_GetTotalGoldSpent(ent_id: i32, iPlayerID: i32) -> i32;
        pub fn dota_m_CDOTA_PlayerResource_GetTowerDamageTaken(ent_id: i32, iPlayerID: i32, bTotal: i32) -> f32;
        pub fn dota_m_CDOTA_PlayerResource_GetTowerKills(ent_id: i32, iPlayerID: i32) -> i32;
        pub fn dota_m_CDOTA_PlayerResource_GetUnitShareMaskForPlayer(ent_id: i32, nPlayerID: i32, nOtherPlayerID: i32) -> i32;
        pub fn dota_m_CDOTA_PlayerResource_GetUnreliableGold(ent_id: i32, iPlayerID: i32) -> i32;
        pub fn dota_m_CDOTA_PlayerResource_GetXPPerMin(ent_id: i32, iPlayerID: i32) -> f32;
        pub fn dota_m_CDOTA_PlayerResource_HasCustomGameTicketForPlayerID(ent_id: i32, iPlayerID: i32) -> i32;
        pub fn dota_m_CDOTA_PlayerResource_HasRandomed(ent_id: i32, iPlayerID: i32) -> i32;
        pub fn dota_m_CDOTA_PlayerResource_HasSelectedHero(ent_id: i32, iPlayerID: i32) -> i32;
        pub fn dota_m_CDOTA_PlayerResource_HasSetNetworkedEventActionClaimCount(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_PlayerResource_HaveAllPlayersJoined(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_PlayerResource_IncrementAssists(ent_id: i32, iPlayerID: i32, iVictimID: i32);
        pub fn dota_m_CDOTA_PlayerResource_IncrementClaimedDenies(ent_id: i32, iPlayerID: i32, nValue: i32);
        pub fn dota_m_CDOTA_PlayerResource_IncrementClaimedMisses(ent_id: i32, iPlayerID: i32, nValue: i32);
        pub fn dota_m_CDOTA_PlayerResource_IncrementDeaths(ent_id: i32, iPlayerID: i32, iKillerID: i32);
        pub fn dota_m_CDOTA_PlayerResource_IncrementDenies(ent_id: i32, iPlayerID: i32, nValue: i32);
        pub fn dota_m_CDOTA_PlayerResource_IncrementKills(ent_id: i32, iPlayerID: i32, iVictimID: i32);
        pub fn dota_m_CDOTA_PlayerResource_IncrementLastHitMultikill(ent_id: i32, iPlayerID: i32, nCount: i32);
        pub fn dota_m_CDOTA_PlayerResource_IncrementLastHitStreak(ent_id: i32, iPlayerID: i32, nCount: i32);
        pub fn dota_m_CDOTA_PlayerResource_IncrementLastHits(ent_id: i32, iPlayerID: i32, nCount: i32);
        pub fn dota_m_CDOTA_PlayerResource_IncrementMisses(ent_id: i32, iPlayerID: i32, nValue: i32);
        pub fn dota_m_CDOTA_PlayerResource_IncrementNearbyCreepDeaths(ent_id: i32, iPlayerID: i32, nCreeps: i32);
        pub fn dota_m_CDOTA_PlayerResource_IncrementStreak(ent_id: i32, iPlayerID: i32, nCount: i32);
        pub fn dota_m_CDOTA_PlayerResource_IncrementTotalEarnedXP(ent_id: i32, iPlayerID: i32, iXP: i32, nReason: i32);
        pub fn dota_m_CDOTA_PlayerResource_IsBroadcaster(ent_id: i32, iPlayerID: i32) -> i32;
        pub fn dota_m_CDOTA_PlayerResource_IsDisableHelpSetForPlayerID(ent_id: i32, nPlayerID: i32, nOtherPlayerID: i32) -> i32;
        pub fn dota_m_CDOTA_PlayerResource_IsFakeClient(ent_id: i32, iPlayerID: i32) -> i32;
        pub fn dota_m_CDOTA_PlayerResource_IsHeroSelected(ent_id: i32, pHeroname_ptr: *const u8, pHeroname_len: usize, bIgnoreUnrevealedPick: i32) -> i32;
        pub fn dota_m_CDOTA_PlayerResource_IsHeroSharedWithPlayerID(ent_id: i32, nUnitOwnerPlayerID: i32, nOtherPlayerID: i32) -> i32;
        pub fn dota_m_CDOTA_PlayerResource_IsValidPlayer(ent_id: i32, iPlayerID: i32) -> i32;
        pub fn dota_m_CDOTA_PlayerResource_IsValidPlayerID(ent_id: i32, iPlayerID: i32) -> i32;
        pub fn dota_m_CDOTA_PlayerResource_IsValidTeamPlayer(ent_id: i32, iPlayerID: i32) -> i32;
        pub fn dota_m_CDOTA_PlayerResource_IsValidTeamPlayerID(ent_id: i32, nPlayerID: i32) -> i32;
        pub fn dota_m_CDOTA_PlayerResource_ModifyGold(ent_id: i32, iPlayerID: i32, iGoldChange: i32, bReliable: i32, nReason: i32) -> i32;
        pub fn dota_m_CDOTA_PlayerResource_NumPlayers(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_PlayerResource_NumTeamPlayers(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_PlayerResource_RecordConsumableAbilityChargeChange(ent_id: i32, iPlayerID: i32, item_definition_index: i32, nChargeIncrementOrDecrement: i32);
        pub fn dota_m_CDOTA_PlayerResource_RecordEventActionGrant(ent_id: i32, iPlayerID: i32, eEvent: i32, unActionID: i32, unAudit: i32, unQuantity: i32, unAuditData: i32);
        pub fn dota_m_CDOTA_PlayerResource_RecordEventActionGrantForPrimaryEvent(ent_id: i32, iPlayerID: i32, pszActionName_ptr: *const u8, pszActionName_len: usize, unAudit: i32, unQuantity: i32, unAuditData: i32);
        pub fn dota_m_CDOTA_PlayerResource_ReplaceHeroWith(ent_id: i32, iPlayerID: i32, pszHeroClass_ptr: *const u8, pszHeroClass_len: usize, nGold: i32, nXP: i32) -> i32;
        pub fn dota_m_CDOTA_PlayerResource_ReplaceHeroWithNoTransfer(ent_id: i32, iPlayerID: i32, pszHeroClass_ptr: *const u8, pszHeroClass_len: usize, nGold: i32, nXP: i32) -> i32;
        pub fn dota_m_CDOTA_PlayerResource_ResetBuybackCostTime(ent_id: i32, nPlayerID: i32);
        pub fn dota_m_CDOTA_PlayerResource_ResetTotalEarnedGold(ent_id: i32, iPlayerID: i32);
        pub fn dota_m_CDOTA_PlayerResource_SetBuybackCooldownTime(ent_id: i32, nPlayerID: i32, flBuybackCooldown: f32);
        pub fn dota_m_CDOTA_PlayerResource_SetBuybackGoldLimitTime(ent_id: i32, nPlayerID: i32, flBuybackCooldown: f32);
        pub fn dota_m_CDOTA_PlayerResource_SetCameraTarget(ent_id: i32, nPlayerID: i32, hTarget: i32);
        pub fn dota_m_CDOTA_PlayerResource_SetCanRepick(ent_id: i32, iPlayerID: i32, bCanRepick: i32);
        pub fn dota_m_CDOTA_PlayerResource_SetCustomBuybackCooldown(ent_id: i32, iPlayerID: i32, flCooldownTime: f32);
        pub fn dota_m_CDOTA_PlayerResource_SetCustomBuybackCost(ent_id: i32, iPlayerID: i32, iGoldCost: i32);
        pub fn dota_m_CDOTA_PlayerResource_SetCustomIntParam(ent_id: i32, iPlayerID: i32, iParam: i32);
        pub fn dota_m_CDOTA_PlayerResource_SetCustomPlayerColor(ent_id: i32, iPlayerID: i32, r: i32, g: i32, b: i32);
        pub fn dota_m_CDOTA_PlayerResource_SetCustomTeamAssignment(ent_id: i32, iPlayerID: i32, iTeamAssignment: i32);
        pub fn dota_m_CDOTA_PlayerResource_SetGold(ent_id: i32, iPlayerID: i32, iGold: i32, bReliable: i32);
        pub fn dota_m_CDOTA_PlayerResource_SetHasRandomed(ent_id: i32, iPlayerID: i32);
        pub fn dota_m_CDOTA_PlayerResource_SetLastBuybackTime(ent_id: i32, iPlayerID: i32, flLastBuybackTime: f32);
        pub fn dota_m_CDOTA_PlayerResource_SetOverrideSelectionEntity(ent_id: i32, nPlayerID: i32, hEntity: i32);
        pub fn dota_m_CDOTA_PlayerResource_SetUnitShareMaskForPlayer(ent_id: i32, nPlayerID: i32, nOtherPlayerID: i32, nFlag: i32, bState: i32);
        pub fn dota_m_CDOTA_PlayerResource_SpendGold(ent_id: i32, iPlayerID: i32, iCost: i32, iReason: i32);
        pub fn dota_m_CDOTA_PlayerResource_UpdateTeamSlot(ent_id: i32, iPlayerID: i32, iTeamNumber: i32, desiredSlot: i32);
        pub fn dota_m_CDOTA_PlayerResource_WhoSelectedHero(ent_id: i32, pHeroFilename_ptr: *const u8, pHeroFilename_len: usize, bIgnoreUnrevealedPick: i32) -> i32;
        pub fn dota_m_CDOTA_ShopTrigger_GetShopType(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_ShopTrigger_SetShopType(ent_id: i32, eShopType: i32);
        pub fn dota_m_CDOTA_SimpleObstruction_IsEnabled(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_SimpleObstruction_SetEnabled(ent_id: i32, bEnabled: i32, bForce: i32);
        pub fn dota_m_CDOTA_Unit_Courier_RespawnCourier(ent_id: i32);
        pub fn dota_m_CDOTA_Unit_Courier_UpgradeCourier(ent_id: i32, iLevel: i32);
        pub fn dota_m_CDOTA_Unit_CustomGameAnnouncer_SetServerAuthoritative(ent_id: i32, bIsServerAuthoritative: i32);
        pub fn dota_m_CDOTA_Unit_CustomGameAnnouncerAghanim_SetAnimation(ent_id: i32, pAnimation_ptr: *const u8, pAnimation_len: usize);
        pub fn dota_m_CDOTA_Unit_CustomGameAnnouncerAghanim_SetServerAuthoritative(ent_id: i32, bIsServerAuthoritative: i32);
        pub fn dota_m_CDOTA_Unit_Nian_GetHorn(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_Unit_Nian_GetTail(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_Unit_Nian_IsHornAlive(ent_id: i32) -> i32;
        pub fn dota_m_CDOTA_Unit_Nian_IsTailAlive(ent_id: i32) -> i32;
        pub fn dota_m_CDebugOverlayScriptHelper_Box(ent_id: i32, arg1_x: f32, arg1_y: f32, arg1_z: f32, arg2_x: f32, arg2_y: f32, arg2_z: f32, arg3: i32, arg4: i32, arg5: i32, arg6: i32, arg7: i32, arg8: f32);
        pub fn dota_m_CDebugOverlayScriptHelper_CircleScreenOriented(ent_id: i32, arg1_x: f32, arg1_y: f32, arg1_z: f32, arg2: f32, arg3: i32, arg4: i32, arg5: i32, arg6: i32, arg7: i32, arg8: f32);
        pub fn dota_m_CDebugOverlayScriptHelper_Cone(ent_id: i32, arg1_x: f32, arg1_y: f32, arg1_z: f32, arg2_x: f32, arg2_y: f32, arg2_z: f32, arg3: f32, arg4: f32, arg5: i32, arg6: i32, arg7: i32, arg8: i32, arg9: i32, arg10: f32);
        pub fn dota_m_CDebugOverlayScriptHelper_Cross(ent_id: i32, arg1_x: f32, arg1_y: f32, arg1_z: f32, arg2: f32, arg3: i32, arg4: i32, arg5: i32, arg6: i32, arg7: i32, arg8: f32);
        pub fn dota_m_CDebugOverlayScriptHelper_Cross3D(ent_id: i32, arg1_x: f32, arg1_y: f32, arg1_z: f32, arg2: f32, arg3: i32, arg4: i32, arg5: i32, arg6: i32, arg7: i32, arg8: f32);
        pub fn dota_m_CDebugOverlayScriptHelper_DrawTickMarkedLine(ent_id: i32, arg1_x: f32, arg1_y: f32, arg1_z: f32, arg2_x: f32, arg2_y: f32, arg2_z: f32, arg3: f32, arg4: i32, arg5: i32, arg6: i32, arg7: i32, arg8: i32, arg9: i32, arg10: f32);
        pub fn dota_m_CDebugOverlayScriptHelper_EntityAttachments(ent_id: i32, arg1: i32, arg2: f32, arg3: f32);
        pub fn dota_m_CDebugOverlayScriptHelper_EntityAxis(ent_id: i32, arg1: i32, arg2: f32, arg3: i32, arg4: f32);
        pub fn dota_m_CDebugOverlayScriptHelper_EntityBounds(ent_id: i32, arg1: i32, arg2: i32, arg3: i32, arg4: i32, arg5: i32, arg6: i32, arg7: f32);
        pub fn dota_m_CDebugOverlayScriptHelper_EntitySkeleton(ent_id: i32, arg1: i32, arg2: f32);
        pub fn dota_m_CDebugOverlayScriptHelper_EntityText(ent_id: i32, arg1: i32, arg2: i32, arg3_ptr: *const u8, arg3_len: usize, arg4: i32, arg5: i32, arg6: i32, arg7: i32, arg8: f32);
        pub fn dota_m_CDebugOverlayScriptHelper_HorzArrow(ent_id: i32, arg1_x: f32, arg1_y: f32, arg1_z: f32, arg2_x: f32, arg2_y: f32, arg2_z: f32, arg3: f32, arg4: i32, arg5: i32, arg6: i32, arg7: i32, arg8: i32, arg9: f32);
        pub fn dota_m_CDebugOverlayScriptHelper_Line(ent_id: i32, arg1_x: f32, arg1_y: f32, arg1_z: f32, arg2_x: f32, arg2_y: f32, arg2_z: f32, arg3: i32, arg4: i32, arg5: i32, arg6: i32, arg7: i32, arg8: f32);
        pub fn dota_m_CDebugOverlayScriptHelper_PopDebugOverlayScope(ent_id: i32);
        pub fn dota_m_CDebugOverlayScriptHelper_SolidCone(ent_id: i32, arg1_x: f32, arg1_y: f32, arg1_z: f32, arg2_x: f32, arg2_y: f32, arg2_z: f32, arg3: f32, arg4: f32, arg5: i32, arg6: i32, arg7: i32, arg8: i32, arg9: i32, arg10: f32);
        pub fn dota_m_CDebugOverlayScriptHelper_Sphere(ent_id: i32, arg1_x: f32, arg1_y: f32, arg1_z: f32, arg2: f32, arg3: i32, arg4: i32, arg5: i32, arg6: i32, arg7: i32, arg8: f32);
        pub fn dota_m_CDebugOverlayScriptHelper_Text(ent_id: i32, arg1_x: f32, arg1_y: f32, arg1_z: f32, arg2: i32, arg3_ptr: *const u8, arg3_len: usize, arg4: f32, arg5: i32, arg6: i32, arg7: i32, arg8: i32, arg9: f32);
        pub fn dota_m_CDebugOverlayScriptHelper_Triangle(ent_id: i32, arg1_x: f32, arg1_y: f32, arg1_z: f32, arg2_x: f32, arg2_y: f32, arg2_z: f32, arg3_x: f32, arg3_y: f32, arg3_z: f32, arg4: i32, arg5: i32, arg6: i32, arg7: i32, arg8: i32, arg9: f32);
        pub fn dota_m_CDebugOverlayScriptHelper_VertArrow(ent_id: i32, arg1_x: f32, arg1_y: f32, arg1_z: f32, arg2_x: f32, arg2_y: f32, arg2_z: f32, arg3: f32, arg4: i32, arg5: i32, arg6: i32, arg7: i32, arg8: i32, arg9: f32);
        pub fn dota_m_CDebugOverlayScriptHelper_YawArrow(ent_id: i32, arg1_x: f32, arg1_y: f32, arg1_z: f32, arg2: f32, arg3: f32, arg4: f32, arg5: i32, arg6: i32, arg7: i32, arg8: i32, arg9: i32, arg10: f32);
        pub fn dota_m_CDotaQuest_AddSubquest(ent_id: i32, hSubquest: i32);
        pub fn dota_m_CDotaQuest_CompleteQuest(ent_id: i32);
        pub fn dota_m_CDotaQuest_GetSubquest(ent_id: i32, nIndex: i32) -> i32;
        pub fn dota_m_CDotaQuest_GetSubquestByName(ent_id: i32, pszName_ptr: *const u8, pszName_len: usize) -> i32;
        pub fn dota_m_CDotaQuest_RemoveSubquest(ent_id: i32, hSubquest: i32);
        pub fn dota_m_CDotaQuest_SetTextReplaceString(ent_id: i32, pszString_ptr: *const u8, pszString_len: usize);
        pub fn dota_m_CDotaQuest_SetTextReplaceValue(ent_id: i32, valueSlot: i32, value: i32);
        pub fn dota_m_CDotaSubquestBase_CompleteSubquest(ent_id: i32);
        pub fn dota_m_CDotaSubquestBase_SetTextReplaceString(ent_id: i32, pszString_ptr: *const u8, pszString_len: usize);
        pub fn dota_m_CDotaSubquestBase_SetTextReplaceValue(ent_id: i32, valueSlot: i32, value: i32);
        pub fn dota_m_CDotaTutorialNPCBlocker_SetEnabled(ent_id: i32, bEnabled: i32);
        pub fn dota_m_CDotaTutorialNPCBlocker_SetOtherBlocker(ent_id: i32, hBlocker: i32);
        pub fn dota_m_CEntities_CreateByClassname(ent_id: i32, arg1_ptr: *const u8, arg1_len: usize) -> i32;
        pub fn dota_m_CEntities_FindByClassname(ent_id: i32, arg1: i32, arg2_ptr: *const u8, arg2_len: usize) -> i32;
        pub fn dota_m_CEntities_FindByModel(ent_id: i32, arg1: i32, arg2_ptr: *const u8, arg2_len: usize) -> i32;
        pub fn dota_m_CEntities_FindByName(ent_id: i32, arg1: i32, arg2_ptr: *const u8, arg2_len: usize) -> i32;
        pub fn dota_m_CEntities_FindByTarget(ent_id: i32, arg1: i32, arg2_ptr: *const u8, arg2_len: usize) -> i32;
        pub fn dota_m_CEntities_First(ent_id: i32) -> i32;
        pub fn dota_m_CEntities_GetLocalPlayer(ent_id: i32) -> i32;
        pub fn dota_m_CEntities_GetLocalPlayerController(ent_id: i32) -> i32;
        pub fn dota_m_CEntities_GetLocalPlayerPawn(ent_id: i32) -> i32;
        pub fn dota_m_CEntities_Next(ent_id: i32, arg1: i32) -> i32;
        pub fn dota_m_CEntityInstance_ConnectOutput(ent_id: i32, arg1_ptr: *const u8, arg1_len: usize, arg2_ptr: *const u8, arg2_len: usize);
        pub fn dota_m_CEntityInstance_Destroy(ent_id: i32);
        pub fn dota_m_CEntityInstance_DisconnectOutput(ent_id: i32, arg1_ptr: *const u8, arg1_len: usize, arg2_ptr: *const u8, arg2_len: usize);
        pub fn dota_m_CEntityInstance_DisconnectRedirectedOutput(ent_id: i32, arg1_ptr: *const u8, arg1_len: usize, arg2_ptr: *const u8, arg2_len: usize, arg3: i32);
        pub fn dota_m_CEntityInstance_GetEntityHandle(ent_id: i32) -> i32;
        pub fn dota_m_CEntityInstance_GetEntityIndex(ent_id: i32) -> i32;
        pub fn dota_m_CEntityInstance_GetIntAttr(ent_id: i32, arg1_ptr: *const u8, arg1_len: usize) -> i32;
        pub fn dota_m_CEntityInstance_GetOrCreatePrivateScriptScope(ent_id: i32) -> i32;
        pub fn dota_m_CEntityInstance_GetOrCreatePublicScriptScope(ent_id: i32) -> i32;
        pub fn dota_m_CEntityInstance_GetPrivateScriptScope(ent_id: i32) -> i32;
        pub fn dota_m_CEntityInstance_GetPublicScriptScope(ent_id: i32) -> i32;
        pub fn dota_m_CEntityInstance_RedirectOutput(ent_id: i32, arg1_ptr: *const u8, arg1_len: usize, arg2_ptr: *const u8, arg2_len: usize, arg3: i32);
        pub fn dota_m_CEntityInstance_RemoveSelf(ent_id: i32);
        pub fn dota_m_CEntityInstance_SetIntAttr(ent_id: i32, arg1_ptr: *const u8, arg1_len: usize, arg2: i32);
        pub fn dota_m_CEntityInstance_entindex(ent_id: i32) -> i32;
        pub fn dota_m_CEnvEntityMaker_SpawnEntity(ent_id: i32);
        pub fn dota_m_CEnvEntityMaker_SpawnEntityAtEntityOrigin(ent_id: i32, hEntity: i32);
        pub fn dota_m_CEnvEntityMaker_SpawnEntityAtNamedEntityOrigin(ent_id: i32, pszName_ptr: *const u8, pszName_len: usize);
        pub fn dota_m_CFoWBlockerRegion_AddRectangularBlocker(ent_id: i32, vMins_x: f32, vMins_y: f32, vMins_z: f32, vMaxs_x: f32, vMaxs_y: f32, vMaxs_z: f32, bClearRegion: i32);
        pub fn dota_m_CFoWBlockerRegion_AddRectangularOutlineBlocker(ent_id: i32, vMins_x: f32, vMins_y: f32, vMins_z: f32, vMaxs_x: f32, vMaxs_y: f32, vMaxs_z: f32, bClearRegion: i32);
        pub fn dota_m_CInfoPlayerStartDota_IsEnabled(ent_id: i32) -> i32;
        pub fn dota_m_CInfoPlayerStartDota_SetEnabled(ent_id: i32, bEnabled: i32);
        pub fn dota_m_CInfoWorldLayer_HideWorldLayer(ent_id: i32);
        pub fn dota_m_CInfoWorldLayer_ShowWorldLayer(ent_id: i32);
        pub fn dota_m_CLogicRelay_Trigger(ent_id: i32, hActivator: i32, hCaller: i32);
        pub fn dota_m_CNativeOutputs_AddOutput(ent_id: i32, arg1_ptr: *const u8, arg1_len: usize, arg2_ptr: *const u8, arg2_len: usize);
        pub fn dota_m_CNativeOutputs_Init(ent_id: i32, arg1: i32);
        pub fn dota_m_CPhysicsProp_DisableMotion(ent_id: i32);
        pub fn dota_m_CPhysicsProp_EnableMotion(ent_id: i32);
        pub fn dota_m_CPointClientUIWorldPanel_AcceptUserInput(ent_id: i32);
        pub fn dota_m_CPointClientUIWorldPanel_AddCSSClasses(ent_id: i32, pszClasses_ptr: *const u8, pszClasses_len: usize);
        pub fn dota_m_CPointClientUIWorldPanel_IgnoreUserInput(ent_id: i32);
        pub fn dota_m_CPointClientUIWorldPanel_IsGrabbable(ent_id: i32) -> i32;
        pub fn dota_m_CPointClientUIWorldPanel_RemoveCSSClasses(ent_id: i32, pszClasses_ptr: *const u8, pszClasses_len: usize);
        pub fn dota_m_CPointTemplate_DeleteCreatedSpawnGroups(ent_id: i32);
        pub fn dota_m_CPointTemplate_ForceSpawn(ent_id: i32);
        pub fn dota_m_CPointTemplate_GetSpawnedEntities(ent_id: i32) -> i32;
        pub fn dota_m_CPointTemplate_SetSpawnCallback(ent_id: i32, hCallbackFunc: i32, hCallbackScope: i32);
        pub fn dota_m_CPointWorldText_SetMessage(ent_id: i32, pMessage_ptr: *const u8, pMessage_len: usize);
        pub fn dota_m_CSceneEntity_AddBroadcastTeamTarget(ent_id: i32, arg1: i32);
        pub fn dota_m_CSceneEntity_Cancel(ent_id: i32);
        pub fn dota_m_CSceneEntity_EstimateLength(ent_id: i32) -> f32;
        pub fn dota_m_CSceneEntity_FindNamedEntity(ent_id: i32, arg1_ptr: *const u8, arg1_len: usize) -> i32;
        pub fn dota_m_CSceneEntity_IsPaused(ent_id: i32) -> i32;
        pub fn dota_m_CSceneEntity_IsPlayingBack(ent_id: i32) -> i32;
        pub fn dota_m_CSceneEntity_RemoveBroadcastTeamTarget(ent_id: i32, arg1: i32);
        pub fn dota_m_CSceneEntity_Start(ent_id: i32, arg1: i32);
        pub fn dota_m_CScriptHeroList_GetHero(ent_id: i32, arg1: i32) -> i32;
        pub fn dota_m_CScriptHeroList_GetHeroCount(ent_id: i32) -> i32;
        pub fn dota_m_CScriptParticleManager_CreateParticle(ent_id: i32, arg1_ptr: *const u8, arg1_len: usize, arg2: i32, arg3: i32) -> i32;
        pub fn dota_m_CScriptParticleManager_CreateParticleForPlayer(ent_id: i32, arg1_ptr: *const u8, arg1_len: usize, arg2: i32, arg3: i32, arg4: i32) -> i32;
        pub fn dota_m_CScriptParticleManager_CreateParticleForTeam(ent_id: i32, arg1_ptr: *const u8, arg1_len: usize, arg2: i32, arg3: i32, arg4: i32) -> i32;
        pub fn dota_m_CScriptParticleManager_DestroyParticle(ent_id: i32, arg1: i32, arg2: i32);
        pub fn dota_m_CScriptParticleManager_ReleaseParticleIndex(ent_id: i32, arg1: i32);
        pub fn dota_m_CScriptParticleManager_SetParticleAlwaysSimulate(ent_id: i32, arg1: i32);
        pub fn dota_m_CScriptParticleManager_SetParticleControl(ent_id: i32, arg1: i32, arg2: i32, arg3_x: f32, arg3_y: f32, arg3_z: f32);
        pub fn dota_m_CScriptParticleManager_SetParticleControlForward(ent_id: i32, int_nFXIndex: i32, int_nPoint: i32, vForward_x: f32, vForward_y: f32, vForward_z: f32);
        pub fn dota_m_CScriptParticleManager_SetParticleControlOrientation(ent_id: i32, arg1: i32, arg2: i32, arg3_x: f32, arg3_y: f32, arg3_z: f32, arg4_x: f32, arg4_y: f32, arg4_z: f32, arg5_x: f32, arg5_y: f32, arg5_z: f32);
        pub fn dota_m_CScriptParticleManager_SetParticleControlOrientationFLU(ent_id: i32, arg1: i32, arg2: i32, arg3_x: f32, arg3_y: f32, arg3_z: f32, arg4_x: f32, arg4_y: f32, arg4_z: f32, arg5_x: f32, arg5_y: f32, arg5_z: f32);
        pub fn dota_m_CScriptParticleManager_SetParticleControlTransform(ent_id: i32, int_nFXIndex: i32, int_nPoint: i32, vOrigin_x: f32, vOrigin_y: f32, vOrigin_z: f32, qAngles_x: f32, qAngles_y: f32, qAngles_z: f32);
        pub fn dota_m_CScriptParticleManager_SetParticleControlTransformForward(ent_id: i32, int_nFXIndex: i32, int_nPoint: i32, vOrigin_x: f32, vOrigin_y: f32, vOrigin_z: f32, vForward_x: f32, vForward_y: f32, vForward_z: f32);
        pub fn dota_m_CScriptParticleManager_SetParticleFoWProperties(ent_id: i32, arg1: i32, arg2: i32, arg3: i32, arg4: f32);
        pub fn dota_m_CScriptParticleManager_SetParticleShouldCheckFoW(ent_id: i32, arg1: i32, arg2: i32) -> i32;
        pub fn dota_m_CScriptPrecacheContext_AddResource(ent_id: i32, arg1_ptr: *const u8, arg1_len: usize);
        pub fn dota_m_Convars_GetCommandClient(ent_id: i32) -> i32;
        pub fn dota_m_Convars_GetDOTACommandClient(ent_id: i32) -> i32;
        pub fn dota_m_Convars_RegisterCommand(ent_id: i32, arg1_ptr: *const u8, arg1_len: usize, arg2: i32, arg3_ptr: *const u8, arg3_len: usize, arg4: i32);
        pub fn dota_m_Convars_RegisterConvar(ent_id: i32, arg1_ptr: *const u8, arg1_len: usize, arg2_ptr: *const u8, arg2_len: usize, arg3_ptr: *const u8, arg3_len: usize, arg4: i32);
        pub fn dota_m_Convars_SetBool(ent_id: i32, arg1_ptr: *const u8, arg1_len: usize, arg2: i32);
        pub fn dota_m_Convars_SetFloat(ent_id: i32, arg1_ptr: *const u8, arg1_len: usize, arg2: f32);
        pub fn dota_m_Convars_SetInt(ent_id: i32, arg1_ptr: *const u8, arg1_len: usize, arg2: i32);
        pub fn dota_m_Convars_SetStr(ent_id: i32, arg1_ptr: *const u8, arg1_len: usize, arg2_ptr: *const u8, arg2_len: usize);
        pub fn dota_m_GridNav_CanFindPath(ent_id: i32, vStart_x: f32, vStart_y: f32, vStart_z: f32, vEnd_x: f32, vEnd_y: f32, vEnd_z: f32) -> i32;
        pub fn dota_m_GridNav_FindPathLength(ent_id: i32, vStart_x: f32, vStart_y: f32, vStart_z: f32, vEnd_x: f32, vEnd_y: f32, vEnd_z: f32) -> f32;
        pub fn dota_m_GridNav_GridPosToWorldCenterX(ent_id: i32, arg1: i32) -> f32;
        pub fn dota_m_GridNav_GridPosToWorldCenterY(ent_id: i32, arg1: i32) -> f32;
        pub fn dota_m_GridNav_RegrowAllTrees(ent_id: i32);
        pub fn dota_m_GridNav_WorldToGridPosX(ent_id: i32, arg1: f32) -> i32;
        pub fn dota_m_GridNav_WorldToGridPosY(ent_id: i32, arg1: f32) -> i32;
        pub fn dota_m_ProjectileManager_ChangeTrackingProjectileSpeed(ent_id: i32, arg1: i32, arg2: i32);
        pub fn dota_m_ProjectileManager_CreateLinearProjectile(ent_id: i32, arg1: i32) -> i32;
        pub fn dota_m_ProjectileManager_CreateTrackingProjectile(ent_id: i32, arg1: i32) -> i32;
        pub fn dota_m_ProjectileManager_DestroyLinearProjectile(ent_id: i32, arg1: i32);
        pub fn dota_m_ProjectileManager_DestroyTrackingProjectile(ent_id: i32, arg1: i32);
        pub fn dota_m_ProjectileManager_GetLinearProjectileRadius(ent_id: i32, arg1: i32) -> f32;
        pub fn dota_m_ProjectileManager_GetLinearProjectileVelocity(ent_id: i32, arg1: i32, out_xyz: *mut f32);
        pub fn dota_m_ProjectileManager_IsValidProjectile(ent_id: i32, arg1: i32) -> i32;
        pub fn dota_m_ProjectileManager_ProjectileDodge(ent_id: i32, arg1: i32);
        pub fn dota_m_ProjectileManager_UpdateLinearProjectileDirection(ent_id: i32, arg1: i32, arg2_x: f32, arg2_y: f32, arg2_z: f32, arg3: f32);
        pub fn dota_m_SteamInfo_IsPublicUniverse(ent_id: i32) -> i32;
        pub fn dota_g_AddFOWViewer(nTeamID: i32, vLocation_x: f32, vLocation_y: f32, vLocation_z: f32, flRadius: f32, flDuration: f32, bObstructedVision: i32) -> i32;
        pub fn dota_g_AngleDiff(arg1: f32, arg2: f32) -> f32;
        pub fn dota_g_AnglesToVector(arg1_x: f32, arg1_y: f32, arg1_z: f32, out_xyz: *mut f32);
        pub fn dota_g_AppendToLogFile(arg1_ptr: *const u8, arg1_len: usize, arg2_ptr: *const u8, arg2_len: usize);
        pub fn dota_g_ApplyDamage(arg1: i32) -> f32;
        pub fn dota_g_CalcClosestPointOnEntityOBB(arg1: i32, arg2_x: f32, arg2_y: f32, arg2_z: f32, out_xyz: *mut f32);
        pub fn dota_g_CalcDistanceBetweenEntityOBB(arg1: i32, arg2: i32) -> f32;
        pub fn dota_g_CalcDistanceToLineSegment2D(arg1_x: f32, arg1_y: f32, arg1_z: f32, arg2_x: f32, arg2_y: f32, arg2_z: f32, arg3_x: f32, arg3_y: f32, arg3_z: f32) -> f32;
        pub fn dota_g_CancelEntityIOEvents(arg1: i32);
        pub fn dota_g_CenterCameraOnUnit(arg1: i32, arg2: i32);
        pub fn dota_g_ClearTeamCustomHealthbarColor(teamNumber: i32);
        pub fn dota_g_CreateEffect(arg1: i32) -> i32;
        pub fn dota_g_CreateHTTPRequest(arg1_ptr: *const u8, arg1_len: usize, arg2_ptr: *const u8, arg2_len: usize) -> i32;
        pub fn dota_g_CreateHTTPRequestScriptVM(arg1_ptr: *const u8, arg1_len: usize, arg2_ptr: *const u8, arg2_len: usize) -> i32;
        pub fn dota_g_CreateHeroForPlayer(arg1_ptr: *const u8, arg1_len: usize, arg2: i32) -> i32;
        pub fn dota_g_CreateItem(arg1_ptr: *const u8, arg1_len: usize, arg2: i32, arg3: i32) -> i32;
        pub fn dota_g_CreateModifierThinker(hCaster: i32, hAbility: i32, modifierName_ptr: *const u8, modifierName_len: usize, paramTable: i32, vOrigin_x: f32, vOrigin_y: f32, vOrigin_z: f32, nTeamNumber: i32, bPhantomBlocker: i32) -> i32;
        pub fn dota_g_CreateSceneEntity(arg1_ptr: *const u8, arg1_len: usize) -> i32;
        pub fn dota_g_CreateUniformRandomStream(arg1: i32) -> i32;
        pub fn dota_g_CrossVectors(arg1_x: f32, arg1_y: f32, arg1_z: f32, arg2_x: f32, arg2_y: f32, arg2_z: f32, out_xyz: *mut f32);
        pub fn dota_g_DOTA_SpawnMapAtPosition(arg1_ptr: *const u8, arg1_len: usize, arg2_x: f32, arg2_y: f32, arg2_z: f32, arg3: i32, arg4: i32, arg5: i32, arg6: i32) -> i32;
        pub fn dota_g_DebugBreak();
        pub fn dota_g_DebugChangeTeam(arg1: i32);
        pub fn dota_g_DebugCreateHeroWithVariant(arg1: i32, arg2_ptr: *const u8, arg2_len: usize, arg3: i32, arg4: i32, arg5: i32, arg6: i32) -> i32;
        pub fn dota_g_DebugCreateUnit(arg1: i32, arg2_ptr: *const u8, arg2_len: usize, arg3: i32, arg4: i32, arg5: i32) -> i32;
        pub fn dota_g_DebugDrawClear();
        pub fn dota_g_DebugDrawScreenTextLine(x: f32, y: f32, lineOffset: i32, text_ptr: *const u8, text_len: usize, r: i32, g: i32, b: i32, a: i32, duration: f32);
        pub fn dota_g_DebugScreenTextPretty(x: f32, y: f32, lineOffset: i32, text_ptr: *const u8, text_len: usize, r: i32, g: i32, b: i32, a: i32, duration: f32, font_ptr: *const u8, font_len: usize, size: i32, bBold: i32);
        pub fn dota_g_DestroyDamageInfo(arg1: i32);
        pub fn dota_g_DisconnectClient(arg1: i32, arg2: i32);
        pub fn dota_g_DoCleaveAttack(arg1: i32, arg2: i32, arg3: i32, arg4: f32, arg5: f32, arg6: f32, arg7: f32, arg8_ptr: *const u8, arg8_len: usize) -> i32;
        pub fn dota_g_DoEntFire(arg1_ptr: *const u8, arg1_len: usize, arg2_ptr: *const u8, arg2_len: usize, arg3_ptr: *const u8, arg3_len: usize, arg4: f32, arg5: i32, arg6: i32);
        pub fn dota_g_DoEntFireByInstanceHandle(arg1: i32, arg2_ptr: *const u8, arg2_len: usize, arg3_ptr: *const u8, arg3_len: usize, arg4: f32, arg5: i32, arg6: i32);
        pub fn dota_g_DoIncludeScript(arg1_ptr: *const u8, arg1_len: usize, arg2: i32) -> i32;
        pub fn dota_g_DoScriptAssert(arg1: i32, arg2_ptr: *const u8, arg2_len: usize);
        pub fn dota_g_DotProduct(arg1_x: f32, arg1_y: f32, arg1_z: f32, arg2_x: f32, arg2_y: f32, arg2_z: f32) -> f32;
        pub fn dota_g_EmitAnnouncerSound(arg1_ptr: *const u8, arg1_len: usize);
        pub fn dota_g_EmitAnnouncerSoundForPlayer(arg1_ptr: *const u8, arg1_len: usize, arg2: i32);
        pub fn dota_g_EmitAnnouncerSoundForTeam(arg1_ptr: *const u8, arg1_len: usize, arg2: i32);
        pub fn dota_g_EmitGlobalSound(arg1_ptr: *const u8, arg1_len: usize);
        pub fn dota_g_EmitSoundOn(arg1_ptr: *const u8, arg1_len: usize, arg2: i32);
        pub fn dota_g_EmitSoundOnClient(arg1_ptr: *const u8, arg1_len: usize, arg2: i32);
        pub fn dota_g_EmitSoundOnEntityForPlayer(arg1_ptr: *const u8, arg1_len: usize, arg2: i32, arg3: i32);
        pub fn dota_g_EntIndexToHScript(arg1: i32) -> i32;
        pub fn dota_g_ExecuteOrderFromTable(arg1: i32);
        pub fn dota_g_ExponentialDecay(arg1: f32, arg2: f32, arg3: f32) -> f32;
        pub fn dota_g_FindClearRandomPositionAroundUnit(arg1: i32, arg2: i32, arg3: i32) -> i32;
        pub fn dota_g_FindSpawnEntityForTeam(arg1: i32) -> i32;
        pub fn dota_g_FireEntityIOInputNameOnly(arg1: i32, arg2_ptr: *const u8, arg2_len: usize);
        pub fn dota_g_FireEntityIOInputString(arg1: i32, arg2_ptr: *const u8, arg2_len: usize, arg3_ptr: *const u8, arg3_len: usize);
        pub fn dota_g_FireEntityIOInputVec(arg1: i32, arg2_ptr: *const u8, arg2_len: usize, arg3_x: f32, arg3_y: f32, arg3_z: f32);
        pub fn dota_g_FireGameEvent(arg1_ptr: *const u8, arg1_len: usize, arg2: i32);
        pub fn dota_g_FireGameEventLocal(arg1_ptr: *const u8, arg1_len: usize, arg2: i32);
        pub fn dota_g_FrameTime() -> f32;
        pub fn dota_g_GetActiveSpawnGroupHandle() -> i32;
        pub fn dota_g_GetEntityIndexForTreeId(arg1: i32) -> i32;
        pub fn dota_g_GetFrameCount() -> i32;
        pub fn dota_g_GetItemCost(arg1_ptr: *const u8, arg1_len: usize) -> i32;
        pub fn dota_g_GetItemDefOwnedCount(arg1: i32, arg2: i32) -> i32;
        pub fn dota_g_GetItemDefQuantity(arg1: i32, arg2: i32) -> i32;
        pub fn dota_g_GetListenServerHost() -> i32;
        pub fn dota_g_GetMaxOutputDelay(arg1: i32, arg2_ptr: *const u8, arg2_len: usize) -> f32;
        pub fn dota_g_GetPhysAngularVelocity(arg1: i32, out_xyz: *mut f32);
        pub fn dota_g_GetPhysVelocity(arg1: i32, out_xyz: *mut f32);
        pub fn dota_g_GetSystemTimeMS() -> f32;
        pub fn dota_g_GetTeamHeroKills(int_teamID: i32) -> i32;
        pub fn dota_g_GetTreeIdForEntityIndex(arg1: i32) -> i32;
        pub fn dota_g_GetWorldMaxX() -> f32;
        pub fn dota_g_GetWorldMaxY() -> f32;
        pub fn dota_g_GetWorldMinX() -> f32;
        pub fn dota_g_GetWorldMinY() -> f32;
        pub fn dota_g_GetXPNeededToReachNextLevel(arg1: i32) -> i32;
        pub fn dota_g_HeroMaxLevel(arg1: i32);
        pub fn dota_g_InitLogFile(arg1_ptr: *const u8, arg1_len: usize, arg2_ptr: *const u8, arg2_len: usize);
        pub fn dota_g_IsClient() -> i32;
        pub fn dota_g_IsDedicatedServer() -> i32;
        pub fn dota_g_IsInToolsMode() -> i32;
        pub fn dota_g_IsMangoTree(arg1: i32) -> i32;
        pub fn dota_g_IsMarkedForDeletion(arg1: i32) -> i32;
        pub fn dota_g_IsServer() -> i32;
        pub fn dota_g_IsUnitInValidPosition(arg1: i32) -> i32;
        pub fn dota_g_IsValidEntity(arg1: i32) -> i32;
        pub fn dota_g_LerpVectors(arg1_x: f32, arg1_y: f32, arg1_z: f32, arg2_x: f32, arg2_y: f32, arg2_z: f32, arg3: f32, out_xyz: *mut f32);
        pub fn dota_g_LimitPathingSearchDepth(arg1: f32);
        pub fn dota_g_LinkLuaModifier(arg1_ptr: *const u8, arg1_len: usize, arg2_ptr: *const u8, arg2_len: usize, arg3: i32);
        pub fn dota_g_ListenToGameEvent(arg1_ptr: *const u8, arg1_len: usize, arg2: i32, arg3: i32) -> i32;
        pub fn dota_g_MakeStringToken(arg1_ptr: *const u8, arg1_len: usize) -> i32;
        pub fn dota_g_ManuallyTriggerSpawnGroupCompletion(arg1: i32);
        pub fn dota_g_MinimapEvent(arg1: i32, arg2: i32, arg3: i32, arg4: i32, arg5: i32, arg6: i32);
        pub fn dota_g_Msg(arg1_ptr: *const u8, arg1_len: usize);
        pub fn dota_g_PauseGame(arg1: i32);
        pub fn dota_g_Plat_FloatTime() -> f32;
        pub fn dota_g_PlayerInstanceFromIndex(arg1: i32) -> i32;
        pub fn dota_g_PrecacheEntityFromTable(arg1_ptr: *const u8, arg1_len: usize, arg2: i32, arg3: i32);
        pub fn dota_g_PrecacheEntityListFromTable(arg1: i32, arg2: i32);
        pub fn dota_g_PrecacheItemByNameAsync(arg1_ptr: *const u8, arg1_len: usize, arg2: i32);
        pub fn dota_g_PrecacheItemByNameSync(arg1_ptr: *const u8, arg1_len: usize, arg2: i32);
        pub fn dota_g_PrecacheModel(arg1_ptr: *const u8, arg1_len: usize, arg2: i32);
        pub fn dota_g_PrecacheResource(arg1_ptr: *const u8, arg1_len: usize, arg2_ptr: *const u8, arg2_len: usize, arg3: i32);
        pub fn dota_g_PrecacheUnitByNameAsync(arg1_ptr: *const u8, arg1_len: usize, arg2: i32, arg3: i32);
        pub fn dota_g_PrecacheUnitByNameSync(arg1_ptr: *const u8, arg1_len: usize, arg2: i32, arg3: i32);
        pub fn dota_g_PrecacheUnitFromTableAsync(arg1: i32, arg2: i32);
        pub fn dota_g_PrecacheUnitFromTableSync(arg1: i32, arg2: i32);
        pub fn dota_g_PrintLinkedConsoleMessage(arg1_ptr: *const u8, arg1_len: usize, arg2_ptr: *const u8, arg2_len: usize);
        pub fn dota_g_QSlerp(arg1_x: f32, arg1_y: f32, arg1_z: f32, arg2_x: f32, arg2_y: f32, arg2_z: f32, arg3: f32, out_xyz: *mut f32);
        pub fn dota_g_RandomFloat(arg1: f32, arg2: f32) -> f32;
        pub fn dota_g_RandomFloatWrapper(arg1: f32, arg2: f32) -> f32;
        pub fn dota_g_RandomInt(arg1: i32, arg2: i32) -> i32;
        pub fn dota_g_RandomVector(arg1: f32, out_xyz: *mut f32);
        pub fn dota_g_RecordNeutralItemEarned(arg1: i32, arg2: i32, arg3: i32);
        pub fn dota_g_RegisterCustomAnimationScriptForModel(arg1_ptr: *const u8, arg1_len: usize, arg2_ptr: *const u8, arg2_len: usize);
        pub fn dota_g_RegisterSpawnGroupFilterProxy(arg1_ptr: *const u8, arg1_len: usize);
        pub fn dota_g_ReloadMOTD();
        pub fn dota_g_RemoveFOWViewer(nTeamID: i32, nViewerID: i32);
        pub fn dota_g_RemoveSpawnGroupFilterProxy(arg1_ptr: *const u8, arg1_len: usize);
        pub fn dota_g_RollPercentage(int_nPct: i32) -> i32;
        pub fn dota_g_RollPseudoRandomPercentage(arg1: i32, arg2: i32, arg3: i32) -> i32;
        pub fn dota_g_RotateOrientation(arg1_x: f32, arg1_y: f32, arg1_z: f32, arg2_x: f32, arg2_y: f32, arg2_z: f32, out_xyz: *mut f32);
        pub fn dota_g_RotationDelta(arg1_x: f32, arg1_y: f32, arg1_z: f32, arg2_x: f32, arg2_y: f32, arg2_z: f32, out_xyz: *mut f32);
        pub fn dota_g_RotationDeltaAsAngularVelocity(arg1_x: f32, arg1_y: f32, arg1_z: f32, arg2_x: f32, arg2_y: f32, arg2_z: f32, out_xyz: *mut f32);
        pub fn dota_g_Say(arg1: i32, arg2_ptr: *const u8, arg2_len: usize, arg3: i32);
        pub fn dota_g_Script_RandomFloat(arg1: f32, arg2: f32) -> f32;
        pub fn dota_g_Script_RemapValClamped(arg1: f32, arg2: f32, arg3: f32, arg4: f32, arg5: f32) -> f32;
        pub fn dota_g_SendOverheadEventMessage(arg1: i32, arg2: i32, arg3: i32, arg4: i32, arg5: i32);
        pub fn dota_g_SendToConsole(arg1_ptr: *const u8, arg1_len: usize);
        pub fn dota_g_SendToServerConsole(arg1_ptr: *const u8, arg1_len: usize);
        pub fn dota_g_SetOpvarFloatAll(arg1_ptr: *const u8, arg1_len: usize, arg2_ptr: *const u8, arg2_len: usize, arg3_ptr: *const u8, arg3_len: usize, arg4: f32);
        pub fn dota_g_SetOpvarFloatPlayer(arg1_ptr: *const u8, arg1_len: usize, arg2_ptr: *const u8, arg2_len: usize, arg3_ptr: *const u8, arg3_len: usize, arg4: f32, arg5: i32);
        pub fn dota_g_SetPhysAngularVelocity(arg1: i32, arg2_x: f32, arg2_y: f32, arg2_z: f32);
        pub fn dota_g_SetQuestName(arg1_ptr: *const u8, arg1_len: usize);
        pub fn dota_g_SetQuestPhase(arg1: i32);
        pub fn dota_g_SetRenderingEnabled(arg1: i32, arg2: i32);
        pub fn dota_g_SetTeamCustomHealthbarColor(teamNumber: i32, r: i32, g: i32, b: i32);
        pub fn dota_g_ShowCustomHeaderMessage(arg1_ptr: *const u8, arg1_len: usize, arg2: i32, arg3: i32, arg4: f32);
        pub fn dota_g_ShowGenericPopup(arg1_ptr: *const u8, arg1_len: usize, arg2_ptr: *const u8, arg2_len: usize, arg3_ptr: *const u8, arg3_len: usize, arg4_ptr: *const u8, arg4_len: usize, arg5: i32);
        pub fn dota_g_ShowGenericPopupToPlayer(arg1: i32, arg2_ptr: *const u8, arg2_len: usize, arg3_ptr: *const u8, arg3_len: usize, arg4_ptr: *const u8, arg4_len: usize, arg5_ptr: *const u8, arg5_len: usize, arg6: i32);
        pub fn dota_g_ShowMessage(arg1_ptr: *const u8, arg1_len: usize);
        pub fn dota_g_SpawnEntityFromTableAsynchronous(arg1_ptr: *const u8, arg1_len: usize, arg2: i32, arg3: i32, arg4: i32);
        pub fn dota_g_SpawnEntityFromTableSynchronous(arg1_ptr: *const u8, arg1_len: usize, arg2: i32) -> i32;
        pub fn dota_g_SpawnEntityGroupFromTable(arg1: i32, arg2: i32, arg3: i32) -> i32;
        pub fn dota_g_SpawnEntityListFromTableAsynchronous(arg1: i32, arg2: i32) -> i32;
        pub fn dota_g_SpawnEntityListFromTableSynchronous(arg1: i32) -> i32;
        pub fn dota_g_SpawnMangoTree(vPos_x: f32, vPos_y: f32, vPos_z: f32, nTeam: i32, flDuration: f32, flMangoInterval: f32, nInitialMangoes: i32) -> i32;
        pub fn dota_g_SplineVectors(arg1_x: f32, arg1_y: f32, arg1_z: f32, arg2_x: f32, arg2_y: f32, arg2_z: f32, arg3: f32, out_xyz: *mut f32);
        pub fn dota_g_StartSoundEvent(arg1_ptr: *const u8, arg1_len: usize, arg2: i32);
        pub fn dota_g_StartSoundEventReliable(arg1_ptr: *const u8, arg1_len: usize, arg2: i32);
        pub fn dota_g_StartSoundEventUnreliable(arg1_ptr: *const u8, arg1_len: usize, arg2: i32);
        pub fn dota_g_StopEffect(arg1: i32, arg2_ptr: *const u8, arg2_len: usize);
        pub fn dota_g_StopGlobalSound(arg1_ptr: *const u8, arg1_len: usize);
        pub fn dota_g_StopListeningToAllGameEvents(arg1: i32);
        pub fn dota_g_StopListeningToGameEvent(arg1: i32) -> i32;
        pub fn dota_g_StopSoundEvent(arg1_ptr: *const u8, arg1_len: usize, arg2: i32);
        pub fn dota_g_StopSoundOn(arg1_ptr: *const u8, arg1_len: usize, arg2: i32);
        pub fn dota_g_Time() -> f32;
        pub fn dota_g_TraceCollideable(arg1: i32) -> i32;
        pub fn dota_g_TraceHull(arg1: i32) -> i32;
        pub fn dota_g_TraceLine(arg1: i32) -> i32;
        pub fn dota_g_UTIL_MessageText(arg1: i32, arg2_ptr: *const u8, arg2_len: usize, arg3: i32, arg4: i32, arg5: i32, arg6: i32);
        pub fn dota_g_UTIL_MessageTextAll(arg1_ptr: *const u8, arg1_len: usize, arg2: i32, arg3: i32, arg4: i32, arg5: i32);
        pub fn dota_g_UTIL_MessageTextAll_WithContext(arg1_ptr: *const u8, arg1_len: usize, arg2: i32, arg3: i32, arg4: i32, arg5: i32, arg6: i32);
        pub fn dota_g_UTIL_MessageText_WithContext(arg1: i32, arg2_ptr: *const u8, arg2_len: usize, arg3: i32, arg4: i32, arg5: i32, arg6: i32, arg7: i32);
        pub fn dota_g_UTIL_Remove(arg1: i32);
        pub fn dota_g_UTIL_RemoveImmediate(arg1: i32);
        pub fn dota_g_UTIL_ResetMessageText(arg1: i32);
        pub fn dota_g_UTIL_ResetMessageTextAll();
        pub fn dota_g_UnitFilter(arg1: i32, arg2: i32, arg3: i32, arg4: i32, arg5: i32) -> i32;
        pub fn dota_g_UnloadSpawnGroup(arg1_ptr: *const u8, arg1_len: usize);
        pub fn dota_g_UnloadSpawnGroupByHandle(arg1: i32);
        pub fn dota_g_UpdateEventPoints(hEventPointData: i32);
        pub fn dota_g_UserIDToControllerHScript(arg1: i32) -> i32;
        pub fn dota_g_VectorAngles(arg1_x: f32, arg1_y: f32, arg1_z: f32, out_xyz: *mut f32);
        pub fn dota_g_VectorToAngles(arg1_x: f32, arg1_y: f32, arg1_z: f32, out_xyz: *mut f32);
        pub fn dota_g_Warning(arg1_ptr: *const u8, arg1_len: usize);
        pub fn dota_g_cvar_getf(arg1_ptr: *const u8, arg1_len: usize) -> f32;
        pub fn dota_g_cvar_setf(arg1_ptr: *const u8, arg1_len: usize, arg2: f32) -> i32;
    }
}

pub mod api {
    use super::raw;
    use crate::entity::Entity;
    use crate::math::Vec3;

    /// Add temporary vision for a given team.
    ///
    /// VScript: `AddFOWViewer` (`server`)
    pub fn add_fow_viewer(nTeamID: i32, vLocation: Vec3, flRadius: f32, flDuration: f32, bObstructedVision: bool) -> i32 { unsafe { raw::dota_g_AddFOWViewer(nTeamID, vLocation.x, vLocation.y, vLocation.z, flRadius, flDuration, if bObstructedVision { 1 } else { 0 }) } }
    /// Returns the number of degrees difference between two yaw angles.
    ///
    /// VScript: `AngleDiff` (`both`)
    pub fn angle_diff(arg1: f32, arg2: f32) -> f32 { unsafe { raw::dota_g_AngleDiff(arg1, arg2) } }
    /// Generate a vector given a QAngles.
    ///
    /// VScript: `AnglesToVector` (`both`)
    pub fn angles_to_vector(arg1: Vec3) -> Vec3 { let mut out = [0.0f32; 3]; unsafe { raw::dota_g_AnglesToVector(arg1.x, arg1.y, arg1.z, out.as_mut_ptr()) }; Vec3::new(out[0], out[1], out[2]) }
    /// VScript: `AppendToLogFile` (`both`)
    pub fn append_to_log_file(arg1: &str, arg2: &str) { unsafe { raw::dota_g_AppendToLogFile(arg1.as_ptr(), arg1.len(), arg2.as_ptr(), arg2.len()) } }
    /// Damage an npc.
    ///
    /// VScript: `ApplyDamage` (`server`)
    pub fn apply_damage(arg1: Entity) -> f32 { unsafe { raw::dota_g_ApplyDamage(arg1.0) } }
    /// Compute the closest point on the OBB of an entity.
    ///
    /// VScript: `CalcClosestPointOnEntityOBB` (`both`)
    pub fn calc_closest_point_on_entity_obb(arg1: Entity, arg2: Vec3) -> Vec3 { let mut out = [0.0f32; 3]; unsafe { raw::dota_g_CalcClosestPointOnEntityOBB(arg1.0, arg2.x, arg2.y, arg2.z, out.as_mut_ptr()) }; Vec3::new(out[0], out[1], out[2]) }
    /// Compute the distance between two entity OBB. A negative return value indicates an input error. A return value of zero indicates that the OBBs are overlapping.
    ///
    /// VScript: `CalcDistanceBetweenEntityOBB` (`both`)
    pub fn calc_distance_between_entity_obb(arg1: Entity, arg2: Entity) -> f32 { unsafe { raw::dota_g_CalcDistanceBetweenEntityOBB(arg1.0, arg2.0) } }
    /// VScript: `CalcDistanceToLineSegment2D` (`both`)
    pub fn calc_distance_to_line_segment2_d(arg1: Vec3, arg2: Vec3, arg3: Vec3) -> f32 { unsafe { raw::dota_g_CalcDistanceToLineSegment2D(arg1.x, arg1.y, arg1.z, arg2.x, arg2.y, arg2.z, arg3.x, arg3.y, arg3.z) } }
    /// Create all I/O events for a particular entity.
    ///
    /// VScript: `CancelEntityIOEvents` (`both`)
    pub fn cancel_entity_io_events(arg1: Entity) { unsafe { raw::dota_g_CancelEntityIOEvents(arg1.0) } }
    /// Centers each players' camera on a unit.
    ///
    /// VScript: `CenterCameraOnUnit` (`server`)
    pub fn center_camera_on_unit(arg1: i32, arg2: Entity) { unsafe { raw::dota_g_CenterCameraOnUnit(arg1, arg2.0) } }
    /// VScript: `ClearTeamCustomHealthbarColor` (`server`)
    pub fn clear_team_custom_healthbar_color(teamNumber: i32) { unsafe { raw::dota_g_ClearTeamCustomHealthbarColor(teamNumber) } }
    /// Pass table - Inputs: entity, effect.
    ///
    /// VScript: `CreateEffect` (`both`)
    pub fn create_effect(arg1: Entity) -> bool { unsafe { raw::dota_g_CreateEffect(arg1.0) != 0 } }
    /// Create an HTTP request.
    ///
    /// VScript: `CreateHTTPRequest` (`both`)
    pub fn create_http_request(arg1: &str, arg2: &str) -> Entity { Entity(unsafe { raw::dota_g_CreateHTTPRequest(arg1.as_ptr(), arg1.len(), arg2.as_ptr(), arg2.len()) }) }
    /// Create an HTTP request.
    ///
    /// VScript: `CreateHTTPRequestScriptVM` (`both`)
    pub fn create_http_request_script_vm(arg1: &str, arg2: &str) -> Entity { Entity(unsafe { raw::dota_g_CreateHTTPRequestScriptVM(arg1.as_ptr(), arg1.len(), arg2.as_ptr(), arg2.len()) }) }
    /// Creates a DOTA hero by its dota_npc_units.txt name and sets it as the given player's controlled hero.
    ///
    /// VScript: `CreateHeroForPlayer` (`server`)
    pub fn create_hero_for_player(arg1: &str, arg2: Entity) -> Entity { Entity(unsafe { raw::dota_g_CreateHeroForPlayer(arg1.as_ptr(), arg1.len(), arg2.0) }) }
    /// Create a DOTA item.
    ///
    /// VScript: `CreateItem` (`server`)
    pub fn create_item(arg1: &str, arg2: Entity, arg3: Entity) -> Entity { Entity(unsafe { raw::dota_g_CreateItem(arg1.as_ptr(), arg1.len(), arg2.0, arg3.0) }) }
    /// Create a modifier not associated with an NPC.
    ///
    /// VScript: `CreateModifierThinker` (`server`)
    pub fn create_modifier_thinker(hCaster: Entity, hAbility: Entity, modifierName: &str, paramTable: Entity, vOrigin: Vec3, nTeamNumber: i32, bPhantomBlocker: bool) -> Entity { Entity(unsafe { raw::dota_g_CreateModifierThinker(hCaster.0, hAbility.0, modifierName.as_ptr(), modifierName.len(), paramTable.0, vOrigin.x, vOrigin.y, vOrigin.z, nTeamNumber, if bPhantomBlocker { 1 } else { 0 }) }) }
    /// Create a scene entity to play the specified scene.
    ///
    /// VScript: `CreateSceneEntity` (`server`)
    pub fn create_scene_entity(arg1: &str) -> Entity { Entity(unsafe { raw::dota_g_CreateSceneEntity(arg1.as_ptr(), arg1.len()) }) }
    /// Creates a separate random number stream.
    ///
    /// VScript: `CreateUniformRandomStream` (`both`)
    pub fn create_uniform_random_stream(arg1: i32) -> Entity { Entity(unsafe { raw::dota_g_CreateUniformRandomStream(arg1) }) }
    /// Cross product between two vectors.
    ///
    /// VScript: `CrossVectors` (`both`)
    pub fn cross_vectors(arg1: Vec3, arg2: Vec3) -> Vec3 { let mut out = [0.0f32; 3]; unsafe { raw::dota_g_CrossVectors(arg1.x, arg1.y, arg1.z, arg2.x, arg2.y, arg2.z, out.as_mut_ptr()) }; Vec3::new(out[0], out[1], out[2]) }
    /// Spawn a .vmap at the target location.
    ///
    /// VScript: `DOTA_SpawnMapAtPosition` (`server`)
    pub fn dota_spawn_map_at_position(arg1: &str, arg2: Vec3, arg3: bool, arg4: Entity, arg5: Entity, arg6: Entity) -> i32 { unsafe { raw::dota_g_DOTA_SpawnMapAtPosition(arg1.as_ptr(), arg1.len(), arg2.x, arg2.y, arg2.z, if arg3 { 1 } else { 0 }, arg4.0, arg5.0, arg6.0) } }
    /// Breaks in the debugger.
    ///
    /// VScript: `DebugBreak` (`both`)
    pub fn debug_break() { unsafe { raw::dota_g_DebugBreak() } }
    /// Changes the team of the hero.
    ///
    /// VScript: `DebugChangeTeam` (`server`)
    pub fn debug_change_team(arg1: Entity) { unsafe { raw::dota_g_DebugChangeTeam(arg1.0) } }
    /// Creates a unit with a specified hero variant, controllable by the specified player.
    ///
    /// VScript: `DebugCreateHeroWithVariant` (`server`)
    pub fn debug_create_hero_with_variant(arg1: Entity, arg2: &str, arg3: i32, arg4: i32, arg5: bool, arg6: Entity) -> i32 { unsafe { raw::dota_g_DebugCreateHeroWithVariant(arg1.0, arg2.as_ptr(), arg2.len(), arg3, arg4, if arg5 { 1 } else { 0 }, arg6.0) } }
    /// Creates a test unit controllable by the specified player.
    ///
    /// VScript: `DebugCreateUnit` (`server`)
    pub fn debug_create_unit(arg1: Entity, arg2: &str, arg3: i32, arg4: bool, arg5: Entity) -> i32 { unsafe { raw::dota_g_DebugCreateUnit(arg1.0, arg2.as_ptr(), arg2.len(), arg3, if arg4 { 1 } else { 0 }, arg5.0) } }
    /// Try to clear all the debug overlay info.
    ///
    /// VScript: `DebugDrawClear` (`both`)
    pub fn debug_draw_clear() { unsafe { raw::dota_g_DebugDrawClear() } }
    /// Draw text with a line offset.
    ///
    /// VScript: `DebugDrawScreenTextLine` (`both`)
    pub fn debug_draw_screen_text_line(x: f32, y: f32, lineOffset: i32, text: &str, r: i32, g: i32, b: i32, a: i32, duration: f32) { unsafe { raw::dota_g_DebugDrawScreenTextLine(x, y, lineOffset, text.as_ptr(), text.len(), r, g, b, a, duration) } }
    /// Draw pretty debug text.
    ///
    /// VScript: `DebugScreenTextPretty` (`both`)
    pub fn debug_screen_text_pretty(x: f32, y: f32, lineOffset: i32, text: &str, r: i32, g: i32, b: i32, a: i32, duration: f32, font: &str, size: i32, bBold: bool) { unsafe { raw::dota_g_DebugScreenTextPretty(x, y, lineOffset, text.as_ptr(), text.len(), r, g, b, a, duration, font.as_ptr(), font.len(), size, if bBold { 1 } else { 0 }) } }
    /// Free a damageinfo object that was created with CreateDamageInfo().
    ///
    /// VScript: `DestroyDamageInfo` (`server`)
    pub fn destroy_damage_info(arg1: Entity) { unsafe { raw::dota_g_DestroyDamageInfo(arg1.0) } }
    /// Kick a specific player from the game.
    ///
    /// VScript: `DisconnectClient` (`server`)
    pub fn disconnect_client(arg1: i32, arg2: bool) { unsafe { raw::dota_g_DisconnectClient(arg1, if arg2 { 1 } else { 0 }) } }
    /// VScript: `DoCleaveAttack` (`server`)
    pub fn do_cleave_attack(arg1: Entity, arg2: Entity, arg3: Entity, arg4: f32, arg5: f32, arg6: f32, arg7: f32, arg8: &str) -> i32 { unsafe { raw::dota_g_DoCleaveAttack(arg1.0, arg2.0, arg3.0, arg4, arg5, arg6, arg7, arg8.as_ptr(), arg8.len()) } }
    /// Generate and entity i/o event.
    ///
    /// VScript: `DoEntFire` (`server`)
    pub fn do_ent_fire(arg1: &str, arg2: &str, arg3: &str, arg4: f32, arg5: Entity, arg6: Entity) { unsafe { raw::dota_g_DoEntFire(arg1.as_ptr(), arg1.len(), arg2.as_ptr(), arg2.len(), arg3.as_ptr(), arg3.len(), arg4, arg5.0, arg6.0) } }
    /// Generate and entity i/o event.
    ///
    /// VScript: `DoEntFireByInstanceHandle` (`server`)
    pub fn do_ent_fire_by_instance_handle(arg1: Entity, arg2: &str, arg3: &str, arg4: f32, arg5: Entity, arg6: Entity) { unsafe { raw::dota_g_DoEntFireByInstanceHandle(arg1.0, arg2.as_ptr(), arg2.len(), arg3.as_ptr(), arg3.len(), arg4, arg5.0, arg6.0) } }
    /// Execute a script (internal).
    ///
    /// VScript: `DoIncludeScript` (`both`)
    pub fn do_include_script(arg1: &str, arg2: Entity) -> bool { unsafe { raw::dota_g_DoIncludeScript(arg1.as_ptr(), arg1.len(), arg2.0) != 0 } }
    /// Asserts the passed in value. Prints out a message and brings up the assert dialog.
    ///
    /// VScript: `DoScriptAssert` (`both`)
    pub fn do_script_assert(arg1: bool, arg2: &str) { unsafe { raw::dota_g_DoScriptAssert(if arg1 { 1 } else { 0 }, arg2.as_ptr(), arg2.len()) } }
    /// VScript: `DotProduct` (`server`)
    pub fn dot_product(arg1: Vec3, arg2: Vec3) -> f32 { unsafe { raw::dota_g_DotProduct(arg1.x, arg1.y, arg1.z, arg2.x, arg2.y, arg2.z) } }
    /// Emit an announcer sound for all players.
    ///
    /// VScript: `EmitAnnouncerSound` (`server`)
    pub fn emit_announcer_sound(arg1: &str) { unsafe { raw::dota_g_EmitAnnouncerSound(arg1.as_ptr(), arg1.len()) } }
    /// Emit an announcer sound for a player.
    ///
    /// VScript: `EmitAnnouncerSoundForPlayer` (`server`)
    pub fn emit_announcer_sound_for_player(arg1: &str, arg2: i32) { unsafe { raw::dota_g_EmitAnnouncerSoundForPlayer(arg1.as_ptr(), arg1.len(), arg2) } }
    /// Emit an announcer sound for a team.
    ///
    /// VScript: `EmitAnnouncerSoundForTeam` (`server`)
    pub fn emit_announcer_sound_for_team(arg1: &str, arg2: i32) { unsafe { raw::dota_g_EmitAnnouncerSoundForTeam(arg1.as_ptr(), arg1.len(), arg2) } }
    /// Play named sound for all players.
    ///
    /// VScript: `EmitGlobalSound` (`server`)
    pub fn emit_global_sound(arg1: &str) { unsafe { raw::dota_g_EmitGlobalSound(arg1.as_ptr(), arg1.len()) } }
    /// Play named sound on Entity.
    ///
    /// VScript: `EmitSoundOn` (`both`)
    pub fn emit_sound_on(arg1: &str, arg2: Entity) { unsafe { raw::dota_g_EmitSoundOn(arg1.as_ptr(), arg1.len(), arg2.0) } }
    /// Play named sound only on the client for the passed in player.
    ///
    /// VScript: `EmitSoundOnClient` (`both`)
    pub fn emit_sound_on_client(arg1: &str, arg2: Entity) { unsafe { raw::dota_g_EmitSoundOnClient(arg1.as_ptr(), arg1.len(), arg2.0) } }
    /// Emit a sound on an entity for only a specific player.
    ///
    /// VScript: `EmitSoundOnEntityForPlayer` (`server`)
    pub fn emit_sound_on_entity_for_player(arg1: &str, arg2: Entity, arg3: i32) { unsafe { raw::dota_g_EmitSoundOnEntityForPlayer(arg1.as_ptr(), arg1.len(), arg2.0, arg3) } }
    /// Turn an entity index integer to an HScript representing that entity's script instance.
    ///
    /// VScript: `EntIndexToHScript` (`both`)
    pub fn ent_index_to_h_script(arg1: i32) -> Entity { Entity(unsafe { raw::dota_g_EntIndexToHScript(arg1) }) }
    /// Issue an order from a script table.
    ///
    /// VScript: `ExecuteOrderFromTable` (`server`)
    pub fn execute_order_from_table(arg1: Entity) { unsafe { raw::dota_g_ExecuteOrderFromTable(arg1.0) } }
    /// Smooth curve decreasing slower as it approaches zero.
    ///
    /// VScript: `ExponentialDecay` (`both`)
    pub fn exponential_decay(arg1: f32, arg2: f32, arg3: f32) -> f32 { unsafe { raw::dota_g_ExponentialDecay(arg1, arg2, arg3) } }
    /// Finds a clear random position around a given target unit, using the target unit's padded collision radius.
    ///
    /// VScript: `FindClearRandomPositionAroundUnit` (`server`)
    pub fn find_clear_random_position_around_unit(arg1: Entity, arg2: Entity, arg3: i32) -> bool { unsafe { raw::dota_g_FindClearRandomPositionAroundUnit(arg1.0, arg2.0, arg3) != 0 } }
    /// Find a spawn point for the given team.
    ///
    /// VScript: `FindSpawnEntityForTeam` (`server`)
    pub fn find_spawn_entity_for_team(arg1: i32) -> Entity { Entity(unsafe { raw::dota_g_FindSpawnEntityForTeam(arg1) }) }
    /// Fire Entity's Action Input w/no data.
    ///
    /// VScript: `FireEntityIOInputNameOnly` (`both`)
    pub fn fire_entity_io_input_name_only(arg1: Entity, arg2: &str) { unsafe { raw::dota_g_FireEntityIOInputNameOnly(arg1.0, arg2.as_ptr(), arg2.len()) } }
    /// Fire Entity's Action Input with passed String - you own the memory.
    ///
    /// VScript: `FireEntityIOInputString` (`both`)
    pub fn fire_entity_io_input_string(arg1: Entity, arg2: &str, arg3: &str) { unsafe { raw::dota_g_FireEntityIOInputString(arg1.0, arg2.as_ptr(), arg2.len(), arg3.as_ptr(), arg3.len()) } }
    /// Fire Entity's Action Input with passed Vector - you own the memory.
    ///
    /// VScript: `FireEntityIOInputVec` (`both`)
    pub fn fire_entity_io_input_vec(arg1: Entity, arg2: &str, arg3: Vec3) { unsafe { raw::dota_g_FireEntityIOInputVec(arg1.0, arg2.as_ptr(), arg2.len(), arg3.x, arg3.y, arg3.z) } }
    /// Fire a game event.
    ///
    /// VScript: `FireGameEvent` (`both`)
    pub fn fire_game_event(arg1: &str, arg2: Entity) { unsafe { raw::dota_g_FireGameEvent(arg1.as_ptr(), arg1.len(), arg2.0) } }
    /// Fire a game event without broadcasting to the client.
    ///
    /// VScript: `FireGameEventLocal` (`both`)
    pub fn fire_game_event_local(arg1: &str, arg2: Entity) { unsafe { raw::dota_g_FireGameEventLocal(arg1.as_ptr(), arg1.len(), arg2.0) } }
    /// Get the time spent on the server in the last frame.
    ///
    /// VScript: `FrameTime` (`both`)
    pub fn frame_time() -> f32 { unsafe { raw::dota_g_FrameTime() } }
    /// Returns the currently active spawn group handle.
    ///
    /// VScript: `GetActiveSpawnGroupHandle` (`both`)
    pub fn get_active_spawn_group_handle() -> i32 { unsafe { raw::dota_g_GetActiveSpawnGroupHandle() } }
    /// Get the enity index for a tree id specified as the entindex_target of a DOTA_UNIT_ORDER_CAST_TARGET_TREE.
    ///
    /// VScript: `GetEntityIndexForTreeId` (`server`)
    pub fn get_entity_index_for_tree_id(arg1: i32) -> i32 { unsafe { raw::dota_g_GetEntityIndexForTreeId(arg1) } }
    /// Returns the engines current frame count.
    ///
    /// VScript: `GetFrameCount` (`both`)
    pub fn get_frame_count() -> i32 { unsafe { raw::dota_g_GetFrameCount() } }
    /// Get the cost of an item by name.
    ///
    /// VScript: `GetItemCost` (`server`)
    pub fn get_item_cost(arg1: &str) -> i32 { unsafe { raw::dota_g_GetItemCost(arg1.as_ptr(), arg1.len()) } }
    /// VScript: `GetItemDefOwnedCount` (`server`)
    pub fn get_item_def_owned_count(arg1: i32, arg2: i32) -> i32 { unsafe { raw::dota_g_GetItemDefOwnedCount(arg1, arg2) } }
    /// VScript: `GetItemDefQuantity` (`server`)
    pub fn get_item_def_quantity(arg1: i32, arg2: i32) -> i32 { unsafe { raw::dota_g_GetItemDefQuantity(arg1, arg2) } }
    /// Get the local player on a listen server.
    ///
    /// VScript: `GetListenServerHost` (`both`)
    pub fn get_listen_server_host() -> Entity { Entity(unsafe { raw::dota_g_GetListenServerHost() }) }
    /// Get the longest delay for all events attached to an output.
    ///
    /// VScript: `GetMaxOutputDelay` (`both`)
    pub fn get_max_output_delay(arg1: Entity, arg2: &str) -> f32 { unsafe { raw::dota_g_GetMaxOutputDelay(arg1.0, arg2.as_ptr(), arg2.len()) } }
    /// Get Angular Velocity for VPHYS or normal object. Returns a vector of the axis of rotation, multiplied by the degrees of rotation per second.
    ///
    /// VScript: `GetPhysAngularVelocity` (`both`)
    pub fn get_phys_angular_velocity(arg1: Entity) -> Vec3 { let mut out = [0.0f32; 3]; unsafe { raw::dota_g_GetPhysAngularVelocity(arg1.0, out.as_mut_ptr()) }; Vec3::new(out[0], out[1], out[2]) }
    /// Get Velocity for VPHYS or normal object.
    ///
    /// VScript: `GetPhysVelocity` (`both`)
    pub fn get_phys_velocity(arg1: Entity) -> Vec3 { let mut out = [0.0f32; 3]; unsafe { raw::dota_g_GetPhysVelocity(arg1.0, out.as_mut_ptr()) }; Vec3::new(out[0], out[1], out[2]) }
    /// Get system time in milliseconds.
    ///
    /// VScript: `GetSystemTimeMS` (`server`)
    pub fn get_system_time_ms() -> f32 { unsafe { raw::dota_g_GetSystemTimeMS() } }
    /// VScript: `GetTeamHeroKills` (`server`)
    pub fn get_team_hero_kills(int_teamID: i32) -> i32 { unsafe { raw::dota_g_GetTeamHeroKills(int_teamID) } }
    /// Given and entity index of a tree, get the tree id for use for use with with unit orders.
    ///
    /// VScript: `GetTreeIdForEntityIndex` (`server`)
    pub fn get_tree_id_for_entity_index(arg1: i32) -> i32 { unsafe { raw::dota_g_GetTreeIdForEntityIndex(arg1) } }
    /// Gets the world's maximum X position.
    ///
    /// VScript: `GetWorldMaxX` (`server`)
    pub fn get_world_max_x() -> f32 { unsafe { raw::dota_g_GetWorldMaxX() } }
    /// Gets the world's maximum Y position.
    ///
    /// VScript: `GetWorldMaxY` (`server`)
    pub fn get_world_max_y() -> f32 { unsafe { raw::dota_g_GetWorldMaxY() } }
    /// Gets the world's minimum X position.
    ///
    /// VScript: `GetWorldMinX` (`server`)
    pub fn get_world_min_x() -> f32 { unsafe { raw::dota_g_GetWorldMinX() } }
    /// Gets the world's minimum Y position.
    ///
    /// VScript: `GetWorldMinY` (`server`)
    pub fn get_world_min_y() -> f32 { unsafe { raw::dota_g_GetWorldMinY() } }
    /// Get amount of XP required to reach the next level.
    ///
    /// VScript: `GetXPNeededToReachNextLevel` (`server`)
    pub fn get_xp_needed_to_reach_next_level(arg1: i32) -> i32 { unsafe { raw::dota_g_GetXPNeededToReachNextLevel(arg1) } }
    /// Max out a hero's level and give them all appropriate abilities and talents.
    ///
    /// VScript: `HeroMaxLevel` (`server`)
    pub fn hero_max_level(arg1: Entity) { unsafe { raw::dota_g_HeroMaxLevel(arg1.0) } }
    /// VScript: `InitLogFile` (`both`)
    pub fn init_log_file(arg1: &str, arg2: &str) { unsafe { raw::dota_g_InitLogFile(arg1.as_ptr(), arg1.len(), arg2.as_ptr(), arg2.len()) } }
    /// Returns true if this is lua running from the client.dll.
    ///
    /// VScript: `IsClient` (`both`)
    pub fn is_client() -> bool { unsafe { raw::dota_g_IsClient() != 0 } }
    /// Returns true if this server is a dedicated server.
    ///
    /// VScript: `IsDedicatedServer` (`both`)
    pub fn is_dedicated_server() -> bool { unsafe { raw::dota_g_IsDedicatedServer() != 0 } }
    /// Returns true if this is lua running within tools mode.
    ///
    /// VScript: `IsInToolsMode` (`both`)
    pub fn is_in_tools_mode() -> bool { unsafe { raw::dota_g_IsInToolsMode() != 0 } }
    /// Is this entity a mango tree? (hEntity).
    ///
    /// VScript: `IsMangoTree` (`server`)
    pub fn is_mango_tree(arg1: Entity) -> bool { unsafe { raw::dota_g_IsMangoTree(arg1.0) != 0 } }
    /// Returns true if the entity is valid and marked for deletion.
    ///
    /// VScript: `IsMarkedForDeletion` (`both`)
    pub fn is_marked_for_deletion(arg1: Entity) -> bool { unsafe { raw::dota_g_IsMarkedForDeletion(arg1.0) != 0 } }
    /// Returns true if this is lua running from the server.dll.
    ///
    /// VScript: `IsServer` (`both`)
    pub fn is_server() -> bool { unsafe { raw::dota_g_IsServer() != 0 } }
    /// Returns true if the unit is in a valid position in the gridnav.
    ///
    /// VScript: `IsUnitInValidPosition` (`server`)
    pub fn is_unit_in_valid_position(arg1: Entity) -> bool { unsafe { raw::dota_g_IsUnitInValidPosition(arg1.0) != 0 } }
    /// Checks to see if the given hScript is a valid entity.
    ///
    /// VScript: `IsValidEntity` (`both`)
    pub fn is_valid_entity(arg1: Entity) -> bool { unsafe { raw::dota_g_IsValidEntity(arg1.0) != 0 } }
    /// Lerp between two vectors by a float factor returning new vector.
    ///
    /// VScript: `LerpVectors` (`both`)
    pub fn lerp_vectors(arg1: Vec3, arg2: Vec3, arg3: f32) -> Vec3 { let mut out = [0.0f32; 3]; unsafe { raw::dota_g_LerpVectors(arg1.x, arg1.y, arg1.z, arg2.x, arg2.y, arg2.z, arg3, out.as_mut_ptr()) }; Vec3::new(out[0], out[1], out[2]) }
    /// Set the limit on the pathfinding search space.
    ///
    /// VScript: `LimitPathingSearchDepth` (`server`)
    pub fn limit_pathing_search_depth(arg1: f32) { unsafe { raw::dota_g_LimitPathingSearchDepth(arg1) } }
    /// Link a lua-defined modifier with the associated class.
    ///
    /// VScript: `LinkLuaModifier` (`both`)
    pub fn link_lua_modifier(arg1: &str, arg2: &str, arg3: i32) { unsafe { raw::dota_g_LinkLuaModifier(arg1.as_ptr(), arg1.len(), arg2.as_ptr(), arg2.len(), arg3) } }
    /// Register as a listener for a game event from script.
    ///
    /// VScript: `ListenToGameEvent` (`both`)
    pub fn listen_to_game_event(arg1: &str, arg2: Entity, arg3: Entity) -> i32 { unsafe { raw::dota_g_ListenToGameEvent(arg1.as_ptr(), arg1.len(), arg2.0, arg3.0) } }
    /// Checks to see if the given hScript is a valid entity.
    ///
    /// VScript: `MakeStringToken` (`both`)
    pub fn make_string_token(arg1: &str) -> i32 { unsafe { raw::dota_g_MakeStringToken(arg1.as_ptr(), arg1.len()) } }
    /// Triggers the creation of entities in a manually-completed spawn group.
    ///
    /// VScript: `ManuallyTriggerSpawnGroupCompletion` (`both`)
    pub fn manually_trigger_spawn_group_completion(arg1: i32) { unsafe { raw::dota_g_ManuallyTriggerSpawnGroupCompletion(arg1) } }
    /// Start a minimap event.
    ///
    /// VScript: `MinimapEvent` (`server`)
    pub fn minimap_event(arg1: i32, arg2: Entity, arg3: i32, arg4: i32, arg5: i32, arg6: i32) { unsafe { raw::dota_g_MinimapEvent(arg1, arg2.0, arg3, arg4, arg5, arg6) } }
    /// Print a message.
    ///
    /// VScript: `Msg` (`both`)
    pub fn msg(arg1: &str) { unsafe { raw::dota_g_Msg(arg1.as_ptr(), arg1.len()) } }
    /// Pause or unpause the game.
    ///
    /// VScript: `PauseGame` (`server`)
    pub fn pause_game(arg1: bool) { unsafe { raw::dota_g_PauseGame(if arg1 { 1 } else { 0 }) } }
    /// Get the current float time from the engine.
    ///
    /// VScript: `Plat_FloatTime` (`both`)
    pub fn plat_float_time() -> f32 { unsafe { raw::dota_g_Plat_FloatTime() } }
    /// Get a script instance of a player by index.
    ///
    /// VScript: `PlayerInstanceFromIndex` (`both`)
    pub fn player_instance_from_index(arg1: i32) -> Entity { Entity(unsafe { raw::dota_g_PlayerInstanceFromIndex(arg1) }) }
    /// Precache an entity from KeyValues in table.
    ///
    /// VScript: `PrecacheEntityFromTable` (`both`)
    pub fn precache_entity_from_table(arg1: &str, arg2: Entity, arg3: Entity) { unsafe { raw::dota_g_PrecacheEntityFromTable(arg1.as_ptr(), arg1.len(), arg2.0, arg3.0) } }
    /// Precache a list of entity KeyValues tables.
    ///
    /// VScript: `PrecacheEntityListFromTable` (`both`)
    pub fn precache_entity_list_from_table(arg1: Entity, arg2: Entity) { unsafe { raw::dota_g_PrecacheEntityListFromTable(arg1.0, arg2.0) } }
    /// Asynchronously precaches a DOTA item by its dota_npc_items.txt name, provides a callback when it's finished.
    ///
    /// VScript: `PrecacheItemByNameAsync` (`server`)
    pub fn precache_item_by_name_async(arg1: &str, arg2: Entity) { unsafe { raw::dota_g_PrecacheItemByNameAsync(arg1.as_ptr(), arg1.len(), arg2.0) } }
    /// Precaches a DOTA item by its dota_npc_items.txt name.
    ///
    /// VScript: `PrecacheItemByNameSync` (`server`)
    pub fn precache_item_by_name_sync(arg1: &str, arg2: Entity) { unsafe { raw::dota_g_PrecacheItemByNameSync(arg1.as_ptr(), arg1.len(), arg2.0) } }
    /// Manually precache a single model.
    ///
    /// VScript: `PrecacheModel` (`server`)
    pub fn precache_model(arg1: &str, arg2: Entity) { unsafe { raw::dota_g_PrecacheModel(arg1.as_ptr(), arg1.len(), arg2.0) } }
    /// Manually precache a single resource.
    ///
    /// VScript: `PrecacheResource` (`server`)
    pub fn precache_resource(arg1: &str, arg2: &str, arg3: Entity) { unsafe { raw::dota_g_PrecacheResource(arg1.as_ptr(), arg1.len(), arg2.as_ptr(), arg2.len(), arg3.0) } }
    /// Asynchronously precaches a DOTA unit by its dota_npc_units.txt name, provides a callback when it's finished.
    ///
    /// VScript: `PrecacheUnitByNameAsync` (`server`)
    pub fn precache_unit_by_name_async(arg1: &str, arg2: Entity, arg3: i32) { unsafe { raw::dota_g_PrecacheUnitByNameAsync(arg1.as_ptr(), arg1.len(), arg2.0, arg3) } }
    /// Precaches a DOTA unit by its dota_npc_units.txt name.
    ///
    /// VScript: `PrecacheUnitByNameSync` (`server`)
    pub fn precache_unit_by_name_sync(arg1: &str, arg2: Entity, arg3: i32) { unsafe { raw::dota_g_PrecacheUnitByNameSync(arg1.as_ptr(), arg1.len(), arg2.0, arg3) } }
    /// Precaches a DOTA unit from a table of entity key values.
    ///
    /// VScript: `PrecacheUnitFromTableAsync` (`server`)
    pub fn precache_unit_from_table_async(arg1: Entity, arg2: Entity) { unsafe { raw::dota_g_PrecacheUnitFromTableAsync(arg1.0, arg2.0) } }
    /// Precaches a DOTA unit from a table of entity key values.
    ///
    /// VScript: `PrecacheUnitFromTableSync` (`server`)
    pub fn precache_unit_from_table_sync(arg1: Entity, arg2: Entity) { unsafe { raw::dota_g_PrecacheUnitFromTableSync(arg1.0, arg2.0) } }
    /// Print a console message with a linked console command.
    ///
    /// VScript: `PrintLinkedConsoleMessage` (`both`)
    pub fn print_linked_console_message(arg1: &str, arg2: &str) { unsafe { raw::dota_g_PrintLinkedConsoleMessage(arg1.as_ptr(), arg1.len(), arg2.as_ptr(), arg2.len()) } }
    /// Spherical lerp of angle from-&gt;to based on time.
    ///
    /// VScript: `QSlerp` (`both`)
    pub fn q_slerp(arg1: Vec3, arg2: Vec3, arg3: f32) -> Vec3 { let mut out = [0.0f32; 3]; unsafe { raw::dota_g_QSlerp(arg1.x, arg1.y, arg1.z, arg2.x, arg2.y, arg2.z, arg3, out.as_mut_ptr()) }; Vec3::new(out[0], out[1], out[2]) }
    /// Get a random float within a range.
    ///
    /// VScript: `RandomFloat` (`server`)
    pub fn random_float(arg1: f32, arg2: f32) -> f32 { unsafe { raw::dota_g_RandomFloat(arg1, arg2) } }
    /// Generate a random floating point number within a range, inclusive.
    ///
    /// VScript: `RandomFloatWrapper` (`both`)
    pub fn random_float_wrapper(arg1: f32, arg2: f32) -> f32 { unsafe { raw::dota_g_RandomFloatWrapper(arg1, arg2) } }
    /// Get a random int within a range.
    ///
    /// VScript: `RandomInt` (`both`)
    pub fn random_int(arg1: i32, arg2: i32) -> i32 { unsafe { raw::dota_g_RandomInt(arg1, arg2) } }
    /// Get a random 2D vector of the given length.
    ///
    /// VScript: `RandomVector` (`server`)
    pub fn random_vector(arg1: f32) -> Vec3 { let mut out = [0.0f32; 3]; unsafe { raw::dota_g_RandomVector(arg1, out.as_mut_ptr()) }; Vec3::new(out[0], out[1], out[2]) }
    /// Record in player resources that a new neutral item has been created, if it hasn't already been, and show a toast.
    ///
    /// VScript: `RecordNeutralItemEarned` (`server`)
    pub fn record_neutral_item_earned(arg1: Entity, arg2: Entity, arg3: i32) { unsafe { raw::dota_g_RecordNeutralItemEarned(arg1.0, arg2.0, arg3) } }
    /// Register a custom animation script to run when a model loads.
    ///
    /// VScript: `RegisterCustomAnimationScriptForModel` (`server`)
    pub fn register_custom_animation_script_for_model(arg1: &str, arg2: &str) { unsafe { raw::dota_g_RegisterCustomAnimationScriptForModel(arg1.as_ptr(), arg1.len(), arg2.as_ptr(), arg2.len()) } }
    /// Create a C proxy for a script-based spawn group filter.
    ///
    /// VScript: `RegisterSpawnGroupFilterProxy` (`both`)
    pub fn register_spawn_group_filter_proxy(arg1: &str) { unsafe { raw::dota_g_RegisterSpawnGroupFilterProxy(arg1.as_ptr(), arg1.len()) } }
    /// Reloads the MotD file.
    ///
    /// VScript: `ReloadMOTD` (`both`)
    pub fn reload_motd() { unsafe { raw::dota_g_ReloadMOTD() } }
    /// Remove temporary vision for a given team.
    ///
    /// VScript: `RemoveFOWViewer` (`server`)
    pub fn remove_fow_viewer(nTeamID: i32, nViewerID: i32) { unsafe { raw::dota_g_RemoveFOWViewer(nTeamID, nViewerID) } }
    /// Remove the C proxy for a script-based spawn group filter.
    ///
    /// VScript: `RemoveSpawnGroupFilterProxy` (`both`)
    pub fn remove_spawn_group_filter_proxy(arg1: &str) { unsafe { raw::dota_g_RemoveSpawnGroupFilterProxy(arg1.as_ptr(), arg1.len()) } }
    /// Rolls a number from 1 to 100 and returns true if the roll is less than or equal to the number specified.
    ///
    /// VScript: `RollPercentage` (`server`)
    pub fn roll_percentage(int_nPct: i32) -> bool { unsafe { raw::dota_g_RollPercentage(int_nPct) != 0 } }
    /// VScript: `RollPseudoRandomPercentage` (`server`)
    pub fn roll_pseudo_random_percentage(arg1: i32, arg2: i32, arg3: Entity) -> bool { unsafe { raw::dota_g_RollPseudoRandomPercentage(arg1, arg2, arg3.0) != 0 } }
    /// Rotate a QAngle by another QAngle.
    ///
    /// VScript: `RotateOrientation` (`both`)
    pub fn rotate_orientation(arg1: Vec3, arg2: Vec3) -> Vec3 { let mut out = [0.0f32; 3]; unsafe { raw::dota_g_RotateOrientation(arg1.x, arg1.y, arg1.z, arg2.x, arg2.y, arg2.z, out.as_mut_ptr()) }; Vec3::new(out[0], out[1], out[2]) }
    /// Find the delta between two QAngles.
    ///
    /// VScript: `RotationDelta` (`both`)
    pub fn rotation_delta(arg1: Vec3, arg2: Vec3) -> Vec3 { let mut out = [0.0f32; 3]; unsafe { raw::dota_g_RotationDelta(arg1.x, arg1.y, arg1.z, arg2.x, arg2.y, arg2.z, out.as_mut_ptr()) }; Vec3::new(out[0], out[1], out[2]) }
    /// Converts delta QAngle to an angular velocity Vector.
    ///
    /// VScript: `RotationDeltaAsAngularVelocity` (`both`)
    pub fn rotation_delta_as_angular_velocity(arg1: Vec3, arg2: Vec3) -> Vec3 { let mut out = [0.0f32; 3]; unsafe { raw::dota_g_RotationDeltaAsAngularVelocity(arg1.x, arg1.y, arg1.z, arg2.x, arg2.y, arg2.z, out.as_mut_ptr()) }; Vec3::new(out[0], out[1], out[2]) }
    /// Have Entity say string, and teamOnly or not.
    ///
    /// VScript: `Say` (`server`)
    pub fn say(arg1: Entity, arg2: &str, arg3: bool) { unsafe { raw::dota_g_Say(arg1.0, arg2.as_ptr(), arg2.len(), if arg3 { 1 } else { 0 }) } }
    /// Get a random float within a range.
    ///
    /// VScript: `Script_RandomFloat` (`both`)
    pub fn script_random_float(arg1: f32, arg2: f32) -> f32 { unsafe { raw::dota_g_Script_RandomFloat(arg1, arg2) } }
    /// RemapValClamped.
    ///
    /// VScript: `Script_RemapValClamped` (`server`)
    pub fn script_remap_val_clamped(arg1: f32, arg2: f32, arg3: f32, arg4: f32, arg5: f32) -> f32 { unsafe { raw::dota_g_Script_RemapValClamped(arg1, arg2, arg3, arg4, arg5) } }
    /// VScript: `SendOverheadEventMessage` (`server`)
    pub fn send_overhead_event_message(arg1: Entity, arg2: i32, arg3: Entity, arg4: i32, arg5: Entity) { unsafe { raw::dota_g_SendOverheadEventMessage(arg1.0, arg2, arg3.0, arg4, arg5.0) } }
    /// Send a string to the console as a client command.
    ///
    /// VScript: `SendToConsole` (`both`)
    pub fn send_to_console(arg1: &str) { unsafe { raw::dota_g_SendToConsole(arg1.as_ptr(), arg1.len()) } }
    /// Send a string to the console as a server command.
    ///
    /// VScript: `SendToServerConsole` (`server`)
    pub fn send_to_server_console(arg1: &str) { unsafe { raw::dota_g_SendToServerConsole(arg1.as_ptr(), arg1.len()) } }
    /// Sets an opvar value for all players.
    ///
    /// VScript: `SetOpvarFloatAll` (`both`)
    pub fn set_opvar_float_all(arg1: &str, arg2: &str, arg3: &str, arg4: f32) { unsafe { raw::dota_g_SetOpvarFloatAll(arg1.as_ptr(), arg1.len(), arg2.as_ptr(), arg2.len(), arg3.as_ptr(), arg3.len(), arg4) } }
    /// Sets an opvar value for a single player.
    ///
    /// VScript: `SetOpvarFloatPlayer` (`both`)
    pub fn set_opvar_float_player(arg1: &str, arg2: &str, arg3: &str, arg4: f32, arg5: Entity) { unsafe { raw::dota_g_SetOpvarFloatPlayer(arg1.as_ptr(), arg1.len(), arg2.as_ptr(), arg2.len(), arg3.as_ptr(), arg3.len(), arg4, arg5.0) } }
    /// Set Angular Velocity for VPHYS or normal object, from a vector of the axis of rotation, multiplied by the degrees of rotation per second.
    ///
    /// VScript: `SetPhysAngularVelocity` (`both`)
    pub fn set_phys_angular_velocity(arg1: Entity, arg2: Vec3) { unsafe { raw::dota_g_SetPhysAngularVelocity(arg1.0, arg2.x, arg2.y, arg2.z) } }
    /// Set the current quest name.
    ///
    /// VScript: `SetQuestName` (`both`)
    pub fn set_quest_name(arg1: &str) { unsafe { raw::dota_g_SetQuestName(arg1.as_ptr(), arg1.len()) } }
    /// Set the current quest phase.
    ///
    /// VScript: `SetQuestPhase` (`both`)
    pub fn set_quest_phase(arg1: i32) { unsafe { raw::dota_g_SetQuestPhase(arg1) } }
    /// Set rendering on/off for an ehandle.
    ///
    /// VScript: `SetRenderingEnabled` (`both`)
    pub fn set_rendering_enabled(arg1: Entity, arg2: bool) { unsafe { raw::dota_g_SetRenderingEnabled(arg1.0, if arg2 { 1 } else { 0 }) } }
    /// VScript: `SetTeamCustomHealthbarColor` (`server`)
    pub fn set_team_custom_healthbar_color(teamNumber: i32, r: i32, g: i32, b: i32) { unsafe { raw::dota_g_SetTeamCustomHealthbarColor(teamNumber, r, g, b) } }
    /// Supports localized strings - %s1 = PlayerName, %s2 = Value, %s3 = TeamName.
    ///
    /// VScript: `ShowCustomHeaderMessage` (`server`)
    pub fn show_custom_header_message(arg1: &str, arg2: i32, arg3: i32, arg4: f32) { unsafe { raw::dota_g_ShowCustomHeaderMessage(arg1.as_ptr(), arg1.len(), arg2, arg3, arg4) } }
    /// Show a generic popup dialog for all players.
    ///
    /// VScript: `ShowGenericPopup` (`server`)
    pub fn show_generic_popup(arg1: &str, arg2: &str, arg3: &str, arg4: &str, arg5: i32) { unsafe { raw::dota_g_ShowGenericPopup(arg1.as_ptr(), arg1.len(), arg2.as_ptr(), arg2.len(), arg3.as_ptr(), arg3.len(), arg4.as_ptr(), arg4.len(), arg5) } }
    /// Show a generic popup dialog to a specific player.
    ///
    /// VScript: `ShowGenericPopupToPlayer` (`server`)
    pub fn show_generic_popup_to_player(arg1: Entity, arg2: &str, arg3: &str, arg4: &str, arg5: &str, arg6: i32) { unsafe { raw::dota_g_ShowGenericPopupToPlayer(arg1.0, arg2.as_ptr(), arg2.len(), arg3.as_ptr(), arg3.len(), arg4.as_ptr(), arg4.len(), arg5.as_ptr(), arg5.len(), arg6) } }
    /// Print a hud message on all clients.
    ///
    /// VScript: `ShowMessage` (`server`)
    pub fn show_message(arg1: &str) { unsafe { raw::dota_g_ShowMessage(arg1.as_ptr(), arg1.len()) } }
    /// Asynchronously spawns a single entity from a table.
    ///
    /// VScript: `SpawnEntityFromTableAsynchronous` (`both`)
    pub fn spawn_entity_from_table_asynchronous(arg1: &str, arg2: Entity, arg3: Entity, arg4: Entity) { unsafe { raw::dota_g_SpawnEntityFromTableAsynchronous(arg1.as_ptr(), arg1.len(), arg2.0, arg3.0, arg4.0) } }
    /// Synchronously spawns a single entity from a table.
    ///
    /// VScript: `SpawnEntityFromTableSynchronous` (`both`)
    pub fn spawn_entity_from_table_synchronous(arg1: &str, arg2: Entity) -> Entity { Entity(unsafe { raw::dota_g_SpawnEntityFromTableSynchronous(arg1.as_ptr(), arg1.len(), arg2.0) }) }
    /// Hierarchically spawn an entity group from a set of spawn tables.
    ///
    /// VScript: `SpawnEntityGroupFromTable` (`both`)
    pub fn spawn_entity_group_from_table(arg1: Entity, arg2: bool, arg3: Entity) -> bool { unsafe { raw::dota_g_SpawnEntityGroupFromTable(arg1.0, if arg2 { 1 } else { 0 }, arg3.0) != 0 } }
    /// Asynchronously spawn an entity group from a list of spawn tables. A callback will be triggered when the spawning is complete.
    ///
    /// VScript: `SpawnEntityListFromTableAsynchronous` (`both`)
    pub fn spawn_entity_list_from_table_asynchronous(arg1: Entity, arg2: Entity) -> i32 { unsafe { raw::dota_g_SpawnEntityListFromTableAsynchronous(arg1.0, arg2.0) } }
    /// Synchronously spawn an entity group from a list of spawn tables.
    ///
    /// VScript: `SpawnEntityListFromTableSynchronous` (`both`)
    pub fn spawn_entity_list_from_table_synchronous(arg1: Entity) -> Entity { Entity(unsafe { raw::dota_g_SpawnEntityListFromTableSynchronous(arg1.0) }) }
    /// Spawn a mango tree.
    ///
    /// VScript: `SpawnMangoTree` (`server`)
    pub fn spawn_mango_tree(vPos: Vec3, nTeam: i32, flDuration: f32, flMangoInterval: f32, nInitialMangoes: i32) -> Entity { Entity(unsafe { raw::dota_g_SpawnMangoTree(vPos.x, vPos.y, vPos.z, nTeam, flDuration, flMangoInterval, nInitialMangoes) }) }
    /// Very basic interpolation of v0 to v1 over t on [0,1].
    ///
    /// VScript: `SplineVectors` (`both`)
    pub fn spline_vectors(arg1: Vec3, arg2: Vec3, arg3: f32) -> Vec3 { let mut out = [0.0f32; 3]; unsafe { raw::dota_g_SplineVectors(arg1.x, arg1.y, arg1.z, arg2.x, arg2.y, arg2.z, arg3, out.as_mut_ptr()) }; Vec3::new(out[0], out[1], out[2]) }
    /// Start a sound event.
    ///
    /// VScript: `StartSoundEvent` (`both`)
    pub fn start_sound_event(arg1: &str, arg2: Entity) { unsafe { raw::dota_g_StartSoundEvent(arg1.as_ptr(), arg1.len(), arg2.0) } }
    /// Start a sound event with reliable delivery.
    ///
    /// VScript: `StartSoundEventReliable` (`both`)
    pub fn start_sound_event_reliable(arg1: &str, arg2: Entity) { unsafe { raw::dota_g_StartSoundEventReliable(arg1.as_ptr(), arg1.len(), arg2.0) } }
    /// Start a sound event with optional delivery.
    ///
    /// VScript: `StartSoundEventUnreliable` (`both`)
    pub fn start_sound_event_unreliable(arg1: &str, arg2: Entity) { unsafe { raw::dota_g_StartSoundEventUnreliable(arg1.as_ptr(), arg1.len(), arg2.0) } }
    /// Pass entity and effect name.
    ///
    /// VScript: `StopEffect` (`both`)
    pub fn stop_effect(arg1: Entity, arg2: &str) { unsafe { raw::dota_g_StopEffect(arg1.0, arg2.as_ptr(), arg2.len()) } }
    /// Stop named sound for all players.
    ///
    /// VScript: `StopGlobalSound` (`server`)
    pub fn stop_global_sound(arg1: &str) { unsafe { raw::dota_g_StopGlobalSound(arg1.as_ptr(), arg1.len()) } }
    /// Stop listening to all game events within a specific context.
    ///
    /// VScript: `StopListeningToAllGameEvents` (`both`)
    pub fn stop_listening_to_all_game_events(arg1: Entity) { unsafe { raw::dota_g_StopListeningToAllGameEvents(arg1.0) } }
    /// Stop listening to a particular game event.
    ///
    /// VScript: `StopListeningToGameEvent` (`both`)
    pub fn stop_listening_to_game_event(arg1: i32) -> bool { unsafe { raw::dota_g_StopListeningToGameEvent(arg1) != 0 } }
    /// Stops a sound event with optional delivery.
    ///
    /// VScript: `StopSoundEvent` (`both`)
    pub fn stop_sound_event(arg1: &str, arg2: Entity) { unsafe { raw::dota_g_StopSoundEvent(arg1.as_ptr(), arg1.len(), arg2.0) } }
    /// Stop named sound on Entity.
    ///
    /// VScript: `StopSoundOn` (`both`)
    pub fn stop_sound_on(arg1: &str, arg2: Entity) { unsafe { raw::dota_g_StopSoundOn(arg1.as_ptr(), arg1.len(), arg2.0) } }
    /// Get the current server time.
    ///
    /// VScript: `Time` (`both`)
    pub fn time() -> f32 { unsafe { raw::dota_g_Time() } }
    /// VScript: `TraceCollideable` (`both`)
    pub fn trace_collideable(arg1: Entity) -> bool { unsafe { raw::dota_g_TraceCollideable(arg1.0) != 0 } }
    /// VScript: `TraceHull` (`both`)
    pub fn trace_hull(arg1: Entity) -> bool { unsafe { raw::dota_g_TraceHull(arg1.0) != 0 } }
    /// VScript: `TraceLine` (`both`)
    pub fn trace_line(arg1: Entity) -> bool { unsafe { raw::dota_g_TraceLine(arg1.0) != 0 } }
    /// Sends colored text to one client.
    ///
    /// VScript: `UTIL_MessageText` (`server`)
    pub fn util_message_text(arg1: i32, arg2: &str, arg3: i32, arg4: i32, arg5: i32, arg6: i32) { unsafe { raw::dota_g_UTIL_MessageText(arg1, arg2.as_ptr(), arg2.len(), arg3, arg4, arg5, arg6) } }
    /// Sends colored text to all clients.
    ///
    /// VScript: `UTIL_MessageTextAll` (`server`)
    pub fn util_message_text_all(arg1: &str, arg2: i32, arg3: i32, arg4: i32, arg5: i32) { unsafe { raw::dota_g_UTIL_MessageTextAll(arg1.as_ptr(), arg1.len(), arg2, arg3, arg4, arg5) } }
    /// Sends colored text to all clients. (Valid context keys: player_id, value, team_id).
    ///
    /// VScript: `UTIL_MessageTextAll_WithContext` (`server`)
    pub fn util_message_text_all_with_context(arg1: &str, arg2: i32, arg3: i32, arg4: i32, arg5: i32, arg6: Entity) { unsafe { raw::dota_g_UTIL_MessageTextAll_WithContext(arg1.as_ptr(), arg1.len(), arg2, arg3, arg4, arg5, arg6.0) } }
    /// Sends colored text to one client. (Valid context keys: player_id, value, team_id).
    ///
    /// VScript: `UTIL_MessageText_WithContext` (`server`)
    pub fn util_message_text_with_context(arg1: i32, arg2: &str, arg3: i32, arg4: i32, arg5: i32, arg6: i32, arg7: Entity) { unsafe { raw::dota_g_UTIL_MessageText_WithContext(arg1, arg2.as_ptr(), arg2.len(), arg3, arg4, arg5, arg6, arg7.0) } }
    /// Removes the specified entity.
    ///
    /// VScript: `UTIL_Remove` (`both`)
    pub fn util_remove(arg1: Entity) { unsafe { raw::dota_g_UTIL_Remove(arg1.0) } }
    /// Immediately removes the specified entity.
    ///
    /// VScript: `UTIL_RemoveImmediate` (`both`)
    pub fn util_remove_immediate(arg1: Entity) { unsafe { raw::dota_g_UTIL_RemoveImmediate(arg1.0) } }
    /// Clear all message text on one client.
    ///
    /// VScript: `UTIL_ResetMessageText` (`server`)
    pub fn util_reset_message_text(arg1: i32) { unsafe { raw::dota_g_UTIL_ResetMessageText(arg1) } }
    /// Clear all message text from all clients.
    ///
    /// VScript: `UTIL_ResetMessageTextAll` (`server`)
    pub fn util_reset_message_text_all() { unsafe { raw::dota_g_UTIL_ResetMessageTextAll() } }
    /// Check if a unit passes a set of filters.
    ///
    /// VScript: `UnitFilter` (`both`)
    pub fn unit_filter(arg1: Entity, arg2: i32, arg3: i32, arg4: i32, arg5: i32) -> i32 { unsafe { raw::dota_g_UnitFilter(arg1.0, arg2, arg3, arg4, arg5) } }
    /// Unload a spawn group by name.
    ///
    /// VScript: `UnloadSpawnGroup` (`both`)
    pub fn unload_spawn_group(arg1: &str) { unsafe { raw::dota_g_UnloadSpawnGroup(arg1.as_ptr(), arg1.len()) } }
    /// Unload a spawn group by handle.
    ///
    /// VScript: `UnloadSpawnGroupByHandle` (`both`)
    pub fn unload_spawn_group_by_handle(arg1: i32) { unsafe { raw::dota_g_UnloadSpawnGroupByHandle(arg1) } }
    /// VScript: `UpdateEventPoints` (`server`)
    pub fn update_event_points(hEventPointData: Entity) { unsafe { raw::dota_g_UpdateEventPoints(hEventPointData.0) } }
    /// Turn a userid integer (typically, fields named 'userid' in game events) to an HScript representing the associated player controller's script instance.
    ///
    /// VScript: `UserIDToControllerHScript` (`both`)
    pub fn user_id_to_controller_h_script(arg1: i32) -> Entity { Entity(unsafe { raw::dota_g_UserIDToControllerHScript(arg1) }) }
    /// VScript: `VectorAngles` (`server`)
    pub fn vector_angles(arg1: Vec3) -> Vec3 { let mut out = [0.0f32; 3]; unsafe { raw::dota_g_VectorAngles(arg1.x, arg1.y, arg1.z, out.as_mut_ptr()) }; Vec3::new(out[0], out[1], out[2]) }
    /// Get Qangles (with no roll) for a Vector.
    ///
    /// VScript: `VectorToAngles` (`both`)
    pub fn vector_to_angles(arg1: Vec3) -> Vec3 { let mut out = [0.0f32; 3]; unsafe { raw::dota_g_VectorToAngles(arg1.x, arg1.y, arg1.z, out.as_mut_ptr()) }; Vec3::new(out[0], out[1], out[2]) }
    /// Print a warning.
    ///
    /// VScript: `Warning` (`both`)
    pub fn warning(arg1: &str) { unsafe { raw::dota_g_Warning(arg1.as_ptr(), arg1.len()) } }
    /// Gets the value of the given cvar, as a float.
    ///
    /// VScript: `cvar_getf` (`both`)
    pub fn cvar_getf(arg1: &str) -> f32 { unsafe { raw::dota_g_cvar_getf(arg1.as_ptr(), arg1.len()) } }
    /// Sets the value of the given cvar, as a float.
    ///
    /// VScript: `cvar_setf` (`both`)
    pub fn cvar_setf(arg1: &str, arg2: f32) -> bool { unsafe { raw::dota_g_cvar_setf(arg1.as_ptr(), arg1.len(), arg2) != 0 } }
}

impl crate::entity::Entity {
    /// Adds the render effect flag.
    ///
    /// VScript: `CBaseEntity:AddEffects` (`server`)
    pub fn add_effects(self, nFlags: i32) { unsafe { raw::dota_m_CBaseEntity_AddEffects(self.0, nFlags) } }
    /// Apply a Velocity Impulse.
    ///
    /// VScript: `CBaseEntity:ApplyAbsVelocityImpulse` (`server`)
    pub fn apply_abs_velocity_impulse(self, vecImpulse: Vec3) { unsafe { raw::dota_m_CBaseEntity_ApplyAbsVelocityImpulse(self.0, vecImpulse.x, vecImpulse.y, vecImpulse.z) } }
    /// Apply an Ang Velocity Impulse.
    ///
    /// VScript: `CBaseEntity:ApplyLocalAngularVelocityImpulse` (`server`)
    pub fn apply_local_angular_velocity_impulse(self, angImpulse: Vec3) { unsafe { raw::dota_m_CBaseEntity_ApplyLocalAngularVelocityImpulse(self.0, angImpulse.x, angImpulse.y, angImpulse.z) } }
    /// Get float value for an entity attribute.
    ///
    /// VScript: `CBaseEntity:Attribute_GetFloatValue` (`server`)
    pub fn attribute_get_float_value(self, pName: &str, flDefault: f32) -> f32 { unsafe { raw::dota_m_CBaseEntity_Attribute_GetFloatValue(self.0, pName.as_ptr(), pName.len(), flDefault) } }
    /// Get int value for an entity attribute.
    ///
    /// VScript: `CBaseEntity:Attribute_GetIntValue` (`server`)
    pub fn attribute_get_int_value(self, pName: &str, nDefault: i32) -> i32 { unsafe { raw::dota_m_CBaseEntity_Attribute_GetIntValue(self.0, pName.as_ptr(), pName.len(), nDefault) } }
    /// Set float value for an entity attribute.
    ///
    /// VScript: `CBaseEntity:Attribute_SetFloatValue` (`server`)
    pub fn attribute_set_float_value(self, pName: &str, flValue: f32) { unsafe { raw::dota_m_CBaseEntity_Attribute_SetFloatValue(self.0, pName.as_ptr(), pName.len(), flValue) } }
    /// Set int value for an entity attribute.
    ///
    /// VScript: `CBaseEntity:Attribute_SetIntValue` (`server`)
    pub fn attribute_set_int_value(self, pName: &str, nValue: i32) { unsafe { raw::dota_m_CBaseEntity_Attribute_SetIntValue(self.0, pName.as_ptr(), pName.len(), nValue) } }
    /// Delete an entity attribute.
    ///
    /// VScript: `CBaseEntity:DeleteAttribute` (`server`)
    pub fn delete_attribute(self, pName: &str) { unsafe { raw::dota_m_CBaseEntity_DeleteAttribute(self.0, pName.as_ptr(), pName.len()) } }
    /// Plays a sound from this entity.
    ///
    /// VScript: `CBaseEntity:EmitSound` (`server`)
    pub fn emit_sound(self, soundname: &str) { unsafe { raw::dota_m_CBaseEntity_EmitSound(self.0, soundname.as_ptr(), soundname.len()) } }
    /// Plays/modifies a sound from this entity. changes sound if nPitch and/or flVol or flSoundTime is &gt; 0.
    ///
    /// VScript: `CBaseEntity:EmitSoundParams` (`server`)
    pub fn emit_sound_params(self, soundname: &str, nPitch: i32, flVolume: f32, flDelay: f32) { unsafe { raw::dota_m_CBaseEntity_EmitSoundParams(self.0, soundname.as_ptr(), soundname.len(), nPitch, flVolume, flDelay) } }
    /// Get the qangles that this entity is looking at.
    ///
    /// VScript: `CBaseEntity:EyeAngles` (`server`)
    pub fn eye_angles(self) -> Vec3 { let mut out = [0.0f32; 3]; unsafe { raw::dota_m_CBaseEntity_EyeAngles(self.0, out.as_mut_ptr()) }; Vec3::new(out[0], out[1], out[2]) }
    /// VScript: `CBaseEntity:FirstMoveChild` (`server`)
    pub fn first_move_child(self) -> Entity { Entity(unsafe { raw::dota_m_CBaseEntity_FirstMoveChild(self.0) }) }
    /// VScript: `CBaseEntity:FollowEntity` (`server`)
    pub fn follow_entity(self, hEnt: Entity, bBoneMerge: bool) { unsafe { raw::dota_m_CBaseEntity_FollowEntity(self.0, hEnt.0, if bBoneMerge { 1 } else { 0 }) } }
    /// HEntity to follow, string BoneOrAttachName.
    ///
    /// VScript: `CBaseEntity:FollowEntityMerge` (`server`)
    pub fn follow_entity_merge(self, hEnt: Entity, pszBoneOrAttachName: &str) { unsafe { raw::dota_m_CBaseEntity_FollowEntityMerge(self.0, hEnt.0, pszBoneOrAttachName.as_ptr(), pszBoneOrAttachName.len()) } }
    /// Returns a table containing the criteria that would be used for response queries on this entity. This is the same as the table that is passed to response rule script function callbacks.
    ///
    /// VScript: `CBaseEntity:GatherCriteria` (`server`)
    pub fn gather_criteria(self, hResult: Entity) { unsafe { raw::dota_m_CBaseEntity_GatherCriteria(self.0, hResult.0) } }
    /// VScript: `CBaseEntity:GetAbsScale` (`server`)
    pub fn get_abs_scale(self) -> f32 { unsafe { raw::dota_m_CBaseEntity_GetAbsScale(self.0) } }
    /// VScript: `CBaseEntity:GetAngles` (`server`)
    pub fn get_angles(self) -> Vec3 { let mut out = [0.0f32; 3]; unsafe { raw::dota_m_CBaseEntity_GetAngles(self.0, out.as_mut_ptr()) }; Vec3::new(out[0], out[1], out[2]) }
    /// Get entity pitch, yaw, roll as a vector.
    ///
    /// VScript: `CBaseEntity:GetAnglesAsVector` (`server`)
    pub fn get_angles_as_vector(self) -> Vec3 { let mut out = [0.0f32; 3]; unsafe { raw::dota_m_CBaseEntity_GetAnglesAsVector(self.0, out.as_mut_ptr()) }; Vec3::new(out[0], out[1], out[2]) }
    /// Get the local angular velocity - returns a vector of pitch,yaw,roll.
    ///
    /// VScript: `CBaseEntity:GetAngularVelocity` (`server`)
    pub fn get_angular_velocity(self) -> Vec3 { let mut out = [0.0f32; 3]; unsafe { raw::dota_m_CBaseEntity_GetAngularVelocity(self.0, out.as_mut_ptr()) }; Vec3::new(out[0], out[1], out[2]) }
    /// Get Base? velocity.
    ///
    /// VScript: `CBaseEntity:GetBaseVelocity` (`server`)
    pub fn get_base_velocity(self) -> Vec3 { let mut out = [0.0f32; 3]; unsafe { raw::dota_m_CBaseEntity_GetBaseVelocity(self.0, out.as_mut_ptr()) }; Vec3::new(out[0], out[1], out[2]) }
    /// Get a vector containing max bounds, centered on object.
    ///
    /// VScript: `CBaseEntity:GetBoundingMaxs` (`server`)
    pub fn get_bounding_maxs(self) -> Vec3 { let mut out = [0.0f32; 3]; unsafe { raw::dota_m_CBaseEntity_GetBoundingMaxs(self.0, out.as_mut_ptr()) }; Vec3::new(out[0], out[1], out[2]) }
    /// Get a vector containing min bounds, centered on object.
    ///
    /// VScript: `CBaseEntity:GetBoundingMins` (`server`)
    pub fn get_bounding_mins(self) -> Vec3 { let mut out = [0.0f32; 3]; unsafe { raw::dota_m_CBaseEntity_GetBoundingMins(self.0, out.as_mut_ptr()) }; Vec3::new(out[0], out[1], out[2]) }
    /// Get the entities parented to this entity.
    ///
    /// VScript: `CBaseEntity:GetChildren` (`server`)
    pub fn get_children(self) -> Entity { Entity(unsafe { raw::dota_m_CBaseEntity_GetChildren(self.0) }) }
    /// Get the forward vector of the entity.
    ///
    /// VScript: `CBaseEntity:GetForwardVector` (`server`)
    pub fn get_forward_vector(self) -> Vec3 { let mut out = [0.0f32; 3]; unsafe { raw::dota_m_CBaseEntity_GetForwardVector(self.0, out.as_mut_ptr()) }; Vec3::new(out[0], out[1], out[2]) }
    /// Get the health of this entity.
    ///
    /// VScript: `CBaseEntity:GetHealth` (`both`)
    pub fn get_health(self) -> i32 { unsafe { raw::dota_m_CBaseEntity_GetHealth(self.0) } }
    /// Get the left vector of the entity.
    ///
    /// VScript: `CBaseEntity:GetLeftVector` (`server`)
    pub fn get_left_vector(self) -> Vec3 { let mut out = [0.0f32; 3]; unsafe { raw::dota_m_CBaseEntity_GetLeftVector(self.0, out.as_mut_ptr()) }; Vec3::new(out[0], out[1], out[2]) }
    /// Get entity local pitch, yaw, roll as a QAngle.
    ///
    /// VScript: `CBaseEntity:GetLocalAngles` (`server`)
    pub fn get_local_angles(self) -> Vec3 { let mut out = [0.0f32; 3]; unsafe { raw::dota_m_CBaseEntity_GetLocalAngles(self.0, out.as_mut_ptr()) }; Vec3::new(out[0], out[1], out[2]) }
    /// Maybe local angvel.
    ///
    /// VScript: `CBaseEntity:GetLocalAngularVelocity` (`server`)
    pub fn get_local_angular_velocity(self) -> Vec3 { let mut out = [0.0f32; 3]; unsafe { raw::dota_m_CBaseEntity_GetLocalAngularVelocity(self.0, out.as_mut_ptr()) }; Vec3::new(out[0], out[1], out[2]) }
    /// Get entity local origin as a Vector.
    ///
    /// VScript: `CBaseEntity:GetLocalOrigin` (`server`)
    pub fn get_local_origin(self) -> Vec3 { let mut out = [0.0f32; 3]; unsafe { raw::dota_m_CBaseEntity_GetLocalOrigin(self.0, out.as_mut_ptr()) }; Vec3::new(out[0], out[1], out[2]) }
    /// VScript: `CBaseEntity:GetLocalScale` (`server`)
    pub fn get_local_scale(self) -> f32 { unsafe { raw::dota_m_CBaseEntity_GetLocalScale(self.0) } }
    /// Get Entity relative velocity.
    ///
    /// VScript: `CBaseEntity:GetLocalVelocity` (`server`)
    pub fn get_local_velocity(self) -> Vec3 { let mut out = [0.0f32; 3]; unsafe { raw::dota_m_CBaseEntity_GetLocalVelocity(self.0, out.as_mut_ptr()) }; Vec3::new(out[0], out[1], out[2]) }
    /// Get the mass of an entity. (returns 0 if it doesn't have a physics object).
    ///
    /// VScript: `CBaseEntity:GetMass` (`server`)
    pub fn get_mass(self) -> f32 { unsafe { raw::dota_m_CBaseEntity_GetMass(self.0) } }
    /// Get the maximum health of this entity.
    ///
    /// VScript: `CBaseEntity:GetMaxHealth` (`both`)
    pub fn get_max_health(self) -> i32 { unsafe { raw::dota_m_CBaseEntity_GetMaxHealth(self.0) } }
    /// If in hierarchy, retrieves the entity's parent.
    ///
    /// VScript: `CBaseEntity:GetMoveParent` (`server`)
    pub fn get_move_parent(self) -> Entity { Entity(unsafe { raw::dota_m_CBaseEntity_GetMoveParent(self.0) }) }
    /// Gets this entity's owner.
    ///
    /// VScript: `CBaseEntity:GetOwner` (`server`)
    pub fn get_owner(self) -> Entity { Entity(unsafe { raw::dota_m_CBaseEntity_GetOwner(self.0) }) }
    /// Get the owner entity, if there is one.
    ///
    /// VScript: `CBaseEntity:GetOwnerEntity` (`server`)
    pub fn get_owner_entity(self) -> Entity { Entity(unsafe { raw::dota_m_CBaseEntity_GetOwnerEntity(self.0) }) }
    /// Get the right vector of the entity. WARNING: This produces a left-handed coordinate system. Use GetLeftVector instead (which is aligned with the y axis of the entity).
    ///
    /// VScript: `CBaseEntity:GetRightVector` (`server`)
    pub fn get_right_vector(self) -> Vec3 { let mut out = [0.0f32; 3]; unsafe { raw::dota_m_CBaseEntity_GetRightVector(self.0, out.as_mut_ptr()) }; Vec3::new(out[0], out[1], out[2]) }
    /// If in hierarchy, walks up the hierarchy to find the root parent.
    ///
    /// VScript: `CBaseEntity:GetRootMoveParent` (`server`)
    pub fn get_root_move_parent(self) -> Entity { Entity(unsafe { raw::dota_m_CBaseEntity_GetRootMoveParent(self.0) }) }
    /// Returns float duration of the sound. Takes soundname and optional actormodelname.
    ///
    /// VScript: `CBaseEntity:GetSoundDuration` (`server`)
    pub fn get_sound_duration(self, soundname: &str, actormodel: &str) -> f32 { unsafe { raw::dota_m_CBaseEntity_GetSoundDuration(self.0, soundname.as_ptr(), soundname.len(), actormodel.as_ptr(), actormodel.len()) } }
    /// Returns the spawn group handle of this entity.
    ///
    /// VScript: `CBaseEntity:GetSpawnGroupHandle` (`server`)
    pub fn get_spawn_group_handle(self) -> i32 { unsafe { raw::dota_m_CBaseEntity_GetSpawnGroupHandle(self.0) } }
    /// Get the team number of this entity.
    ///
    /// VScript: `CBaseEntity:GetTeam` (`server`)
    pub fn get_team(self) -> i32 { unsafe { raw::dota_m_CBaseEntity_GetTeam(self.0) } }
    /// Get the team number of this entity.
    ///
    /// VScript: `CBaseEntity:GetTeamNumber` (`both`)
    pub fn get_team_number(self) -> i32 { unsafe { raw::dota_m_CBaseEntity_GetTeamNumber(self.0) } }
    /// Get the up vector of the entity.
    ///
    /// VScript: `CBaseEntity:GetUpVector` (`server`)
    pub fn get_up_vector(self) -> Vec3 { let mut out = [0.0f32; 3]; unsafe { raw::dota_m_CBaseEntity_GetUpVector(self.0, out.as_mut_ptr()) }; Vec3::new(out[0], out[1], out[2]) }
    /// VScript: `CBaseEntity:GetVelocity` (`server`)
    pub fn get_velocity(self) -> Vec3 { let mut out = [0.0f32; 3]; unsafe { raw::dota_m_CBaseEntity_GetVelocity(self.0, out.as_mut_ptr()) }; Vec3::new(out[0], out[1], out[2]) }
    /// See if an entity has a particular attribute.
    ///
    /// VScript: `CBaseEntity:HasAttribute` (`server`)
    pub fn has_attribute(self, pName: &str) -> bool { unsafe { raw::dota_m_CBaseEntity_HasAttribute(self.0, pName.as_ptr(), pName.len()) != 0 } }
    /// Is this entity alive?
    ///
    /// VScript: `CBaseEntity:IsAlive` (`server`)
    pub fn is_alive(self) -> bool { unsafe { raw::dota_m_CBaseEntity_IsAlive(self.0) != 0 } }
    /// Is this entity a Dota NPC?
    ///
    /// VScript: `CBaseEntity:IsDOTANPC` (`server`)
    pub fn is_dotanpc(self) -> bool { unsafe { raw::dota_m_CBaseEntity_IsDOTANPC(self.0) != 0 } }
    /// Is this entity an CAI_BaseNPC?
    ///
    /// VScript: `CBaseEntity:IsNPC` (`server`)
    pub fn is_npc(self) -> bool { unsafe { raw::dota_m_CBaseEntity_IsNPC(self.0) != 0 } }
    /// Back compat: Is this entity a player pawn *or* controller?
    ///
    /// VScript: `CBaseEntity:IsPlayer` (`server`)
    pub fn is_player(self) -> bool { unsafe { raw::dota_m_CBaseEntity_IsPlayer(self.0) != 0 } }
    /// Is this entity a player controller?
    ///
    /// VScript: `CBaseEntity:IsPlayerController` (`server`)
    pub fn is_player_controller(self) -> bool { unsafe { raw::dota_m_CBaseEntity_IsPlayerController(self.0) != 0 } }
    /// Is this entity a player pawn?
    ///
    /// VScript: `CBaseEntity:IsPlayerPawn` (`server`)
    pub fn is_player_pawn(self) -> bool { unsafe { raw::dota_m_CBaseEntity_IsPlayerPawn(self.0) != 0 } }
    /// VScript: `CBaseEntity:Kill` (`server`)
    pub fn kill(self) { unsafe { raw::dota_m_CBaseEntity_Kill(self.0) } }
    /// VScript: `CBaseEntity:NextMovePeer` (`server`)
    pub fn next_move_peer(self) -> Entity { Entity(unsafe { raw::dota_m_CBaseEntity_NextMovePeer(self.0) }) }
    /// Precache a sound for later playing.
    ///
    /// VScript: `CBaseEntity:PrecacheScriptSound` (`server`)
    pub fn precache_script_sound(self, soundname: &str) { unsafe { raw::dota_m_CBaseEntity_PrecacheScriptSound(self.0, soundname.as_ptr(), soundname.len()) } }
    /// Removes the render effect flag.
    ///
    /// VScript: `CBaseEntity:RemoveEffects` (`server`)
    pub fn remove_effects(self, nFlags: i32) { unsafe { raw::dota_m_CBaseEntity_RemoveEffects(self.0, nFlags) } }
    /// Set entity pitch, yaw, roll by component.
    ///
    /// VScript: `CBaseEntity:SetAbsAngles` (`server`)
    pub fn set_abs_angles(self, fPitch: f32, fYaw: f32, fRoll: f32) { unsafe { raw::dota_m_CBaseEntity_SetAbsAngles(self.0, fPitch, fYaw, fRoll) } }
    /// VScript: `CBaseEntity:SetAbsScale` (`server`)
    pub fn set_abs_scale(self, flScale: f32) { unsafe { raw::dota_m_CBaseEntity_SetAbsScale(self.0, flScale) } }
    /// Set entity pitch, yaw, roll by component.
    ///
    /// VScript: `CBaseEntity:SetAngles` (`server`)
    pub fn set_angles(self, fPitch: f32, fYaw: f32, fRoll: f32) { unsafe { raw::dota_m_CBaseEntity_SetAngles(self.0, fPitch, fYaw, fRoll) } }
    /// Set the local angular velocity.
    ///
    /// VScript: `CBaseEntity:SetAngularVelocity` (`server`)
    pub fn set_angular_velocity(self, pitchVel: f32, yawVel: f32, rollVel: f32) { unsafe { raw::dota_m_CBaseEntity_SetAngularVelocity(self.0, pitchVel, yawVel, rollVel) } }
    /// Set the position of the constraint.
    ///
    /// VScript: `CBaseEntity:SetConstraint` (`server`)
    pub fn set_constraint(self, vPos: Vec3) { unsafe { raw::dota_m_CBaseEntity_SetConstraint(self.0, vPos.x, vPos.y, vPos.z) } }
    /// Store any key/value pair in this entity's dialog contexts. Value must be a string. Will last for duration (set 0 to mean 'forever').
    ///
    /// VScript: `CBaseEntity:SetContext` (`server`)
    pub fn set_context(self, pName: &str, pValue: &str, duration: f32) { unsafe { raw::dota_m_CBaseEntity_SetContext(self.0, pName.as_ptr(), pName.len(), pValue.as_ptr(), pValue.len(), duration) } }
    /// Store any key/value pair in this entity's dialog contexts. Value must be a number (int or float). Will last for duration (set 0 to mean 'forever').
    ///
    /// VScript: `CBaseEntity:SetContextNum` (`server`)
    pub fn set_context_num(self, pName: &str, fValue: f32, duration: f32) { unsafe { raw::dota_m_CBaseEntity_SetContextNum(self.0, pName.as_ptr(), pName.len(), fValue, duration) } }
    /// Set a think function on this entity.
    ///
    /// VScript: `CBaseEntity:SetContextThink` (`both`)
    pub fn set_context_think(self, pszContextName: &str, hThinkFunc: Entity, flInterval: f32) { unsafe { raw::dota_m_CBaseEntity_SetContextThink(self.0, pszContextName.as_ptr(), pszContextName.len(), hThinkFunc.0, flInterval) } }
    /// Set the name of an entity.
    ///
    /// VScript: `CBaseEntity:SetEntityName` (`server`)
    pub fn set_entity_name(self, pName: &str) { unsafe { raw::dota_m_CBaseEntity_SetEntityName(self.0, pName.as_ptr(), pName.len()) } }
    /// Set the orientation of the entity to have this forward vector.
    ///
    /// VScript: `CBaseEntity:SetForwardVector` (`server`)
    pub fn set_forward_vector(self, v: Vec3) { unsafe { raw::dota_m_CBaseEntity_SetForwardVector(self.0, v.x, v.y, v.z) } }
    /// Set PLAYER friction, ignored for objects.
    ///
    /// VScript: `CBaseEntity:SetFriction` (`server`)
    pub fn set_friction(self, flFriction: f32) { unsafe { raw::dota_m_CBaseEntity_SetFriction(self.0, flFriction) } }
    /// Set PLAYER gravity, ignored for objects.
    ///
    /// VScript: `CBaseEntity:SetGravity` (`server`)
    pub fn set_gravity(self, flGravity: f32) { unsafe { raw::dota_m_CBaseEntity_SetGravity(self.0, flGravity) } }
    /// Set entity local pitch, yaw, roll by component.
    ///
    /// VScript: `CBaseEntity:SetLocalAngles` (`server`)
    pub fn set_local_angles(self, fPitch: f32, fYaw: f32, fRoll: f32) { unsafe { raw::dota_m_CBaseEntity_SetLocalAngles(self.0, fPitch, fYaw, fRoll) } }
    /// Set entity local origin from a Vector.
    ///
    /// VScript: `CBaseEntity:SetLocalOrigin` (`server`)
    pub fn set_local_origin(self, origin: Vec3) { unsafe { raw::dota_m_CBaseEntity_SetLocalOrigin(self.0, origin.x, origin.y, origin.z) } }
    /// VScript: `CBaseEntity:SetLocalScale` (`server`)
    pub fn set_local_scale(self, flScale: f32) { unsafe { raw::dota_m_CBaseEntity_SetLocalScale(self.0, flScale) } }
    /// Set the mass of an entity. (does nothing if it doesn't have a physics object).
    ///
    /// VScript: `CBaseEntity:SetMass` (`server`)
    pub fn set_mass(self, flMass: f32) { unsafe { raw::dota_m_CBaseEntity_SetMass(self.0, flMass) } }
    /// Set the maximum health of this entity.
    ///
    /// VScript: `CBaseEntity:SetMaxHealth` (`server`)
    pub fn set_max_health(self, amt: i32) { unsafe { raw::dota_m_CBaseEntity_SetMaxHealth(self.0, amt) } }
    /// VScript: `CBaseEntity:SetOrigin` (`server`)
    pub fn set_origin(self, v: Vec3) { unsafe { raw::dota_m_CBaseEntity_SetOrigin(self.0, v.x, v.y, v.z) } }
    /// Sets this entity's owner. This entity will be returned by GetOwner() and GetOwnerEntity(). GetPlayerOwner() and GetPlayerOwnerID() will be automatically inferred from this entity.
    ///
    /// VScript: `CBaseEntity:SetOwner` (`server`)
    pub fn set_owner(self, pOwner: Entity) { unsafe { raw::dota_m_CBaseEntity_SetOwner(self.0, pOwner.0) } }
    /// Set the parent for this entity.
    ///
    /// VScript: `CBaseEntity:SetParent` (`server`)
    pub fn set_parent(self, hParent: Entity, pAttachmentname: &str) { unsafe { raw::dota_m_CBaseEntity_SetParent(self.0, hParent.0, pAttachmentname.as_ptr(), pAttachmentname.len()) } }
    /// VScript: `CBaseEntity:SetTeam` (`server`)
    pub fn set_team(self, iTeamNum: i32) { unsafe { raw::dota_m_CBaseEntity_SetTeam(self.0, iTeamNum) } }
    /// VScript: `CBaseEntity:SetVelocity` (`server`)
    pub fn set_velocity(self, vecVelocity: Vec3) { unsafe { raw::dota_m_CBaseEntity_SetVelocity(self.0, vecVelocity.x, vecVelocity.y, vecVelocity.z) } }
    /// Stops a named sound playing from this entity.
    ///
    /// VScript: `CBaseEntity:StopSound` (`server`)
    pub fn stop_sound(self, soundname: &str) { unsafe { raw::dota_m_CBaseEntity_StopSound(self.0, soundname.as_ptr(), soundname.len()) } }
    /// Apply damage to this entity. Use CreateDamageInfo() to create a damageinfo object.
    ///
    /// VScript: `CBaseEntity:TakeDamage` (`server`)
    pub fn take_damage(self, hInfo: Entity) -> i32 { unsafe { raw::dota_m_CBaseEntity_TakeDamage(self.0, hInfo.0) } }
    /// Returns the input Vector transformed from world to entity space.
    ///
    /// VScript: `CBaseEntity:TransformPointWorldToEntity` (`server`)
    pub fn transform_point_world_to_entity(self, vPoint: Vec3) -> Vec3 { let mut out = [0.0f32; 3]; unsafe { raw::dota_m_CBaseEntity_TransformPointWorldToEntity(self.0, vPoint.x, vPoint.y, vPoint.z, out.as_mut_ptr()) }; Vec3::new(out[0], out[1], out[2]) }
    /// Fires off this entity's OnTrigger responses.
    ///
    /// VScript: `CBaseEntity:Trigger` (`server`)
    pub fn trigger(self) { unsafe { raw::dota_m_CBaseEntity_Trigger(self.0) } }
    /// Validates the private script scope and creates it if one doesn't exist.
    ///
    /// VScript: `CBaseEntity:ValidatePrivateScriptScope` (`server`)
    pub fn validate_private_script_scope(self) { unsafe { raw::dota_m_CBaseEntity_ValidatePrivateScriptScope(self.0) } }
    /// Add an ability to this unit by name.
    ///
    /// VScript: `CDOTA_BaseNPC:AddAbility` (`server`)
    pub fn add_ability(self, pszAbilityName: &str) -> Entity { Entity(unsafe { raw::dota_m_CDOTA_BaseNPC_AddAbility(self.0, pszAbilityName.as_ptr(), pszAbilityName.len()) }) }
    /// Add an activity modifier that affects future StartGesture calls.
    ///
    /// VScript: `CDOTA_BaseNPC:AddActivityModifier` (`server`)
    pub fn add_activity_modifier(self, szName: &str) { unsafe { raw::dota_m_CDOTA_BaseNPC_AddActivityModifier(self.0, szName.as_ptr(), szName.len()) } }
    /// Add an item to this unit's inventory.
    ///
    /// VScript: `CDOTA_BaseNPC:AddItem` (`server`)
    pub fn add_item(self, hItem: Entity) -> Entity { Entity(unsafe { raw::dota_m_CDOTA_BaseNPC_AddItem(self.0, hItem.0) }) }
    /// Add an item to this unit's inventory.
    ///
    /// VScript: `CDOTA_BaseNPC:AddItemByName` (`server`)
    pub fn add_item_by_name(self, pszItemName: &str) -> Entity { Entity(unsafe { raw::dota_m_CDOTA_BaseNPC_AddItemByName(self.0, pszItemName.as_ptr(), pszItemName.len()) }) }
    /// Add a modifier to this unit.
    ///
    /// VScript: `CDOTA_BaseNPC:AddNewModifier` (`server`)
    pub fn add_new_modifier(self, hCaster: Entity, hAbility: Entity, pszScriptName: &str, hModifierTable: Entity) -> Entity { Entity(unsafe { raw::dota_m_CDOTA_BaseNPC_AddNewModifier(self.0, hCaster.0, hAbility.0, pszScriptName.as_ptr(), pszScriptName.len(), hModifierTable.0) }) }
    /// Adds the no draw flag.
    ///
    /// VScript: `CDOTA_BaseNPC:AddNoDraw` (`server`)
    pub fn add_no_draw(self) { unsafe { raw::dota_m_CDOTA_BaseNPC_AddNoDraw(self.0) } }
    /// Add a speech bubble(1-4 live at a time) to this NPC.
    ///
    /// VScript: `CDOTA_BaseNPC:AddSpeechBubble` (`server`)
    pub fn add_speech_bubble(self, iBubble: i32, pszSpeech: &str, flDuration: f32, unOffsetX: i32, unOffsetY: i32) { unsafe { raw::dota_m_CDOTA_BaseNPC_AddSpeechBubble(self.0, iBubble, pszSpeech.as_ptr(), pszSpeech.len(), flDuration, unOffsetX, unOffsetY) } }
    /// VScript: `CDOTA_BaseNPC:AlertNearbyUnits` (`server`)
    pub fn alert_nearby_units(self, hAttacker: Entity, hAbility: Entity) { unsafe { raw::dota_m_CDOTA_BaseNPC_AlertNearbyUnits(self.0, hAttacker.0, hAbility.0) } }
    /// VScript: `CDOTA_BaseNPC:AngerNearbyUnits` (`server`)
    pub fn anger_nearby_units(self) { unsafe { raw::dota_m_CDOTA_BaseNPC_AngerNearbyUnits(self.0) } }
    /// VScript: `CDOTA_BaseNPC:AttackNoEarlierThan` (`server`)
    pub fn attack_no_earlier_than(self, flTime: f32, flTimeDisparityTolerance: f32) { unsafe { raw::dota_m_CDOTA_BaseNPC_AttackNoEarlierThan(self.0, flTime, flTimeDisparityTolerance) } }
    /// VScript: `CDOTA_BaseNPC:AttackReady` (`server`)
    pub fn attack_ready(self) -> bool { unsafe { raw::dota_m_CDOTA_BaseNPC_AttackReady(self.0) != 0 } }
    /// VScript: `CDOTA_BaseNPC:BoundingRadius2D` (`server`)
    pub fn bounding_radius2_d(self) -> f32 { unsafe { raw::dota_m_CDOTA_BaseNPC_BoundingRadius2D(self.0) } }
    /// VScript: `CDOTA_BaseNPC:CalculateGenericBonuses` (`server`)
    pub fn calculate_generic_bonuses(self) { unsafe { raw::dota_m_CDOTA_BaseNPC_CalculateGenericBonuses(self.0) } }
    /// VScript: `CDOTA_BaseNPC:CanBeSeenByAnyOpposingTeam` (`server`)
    pub fn can_be_seen_by_any_opposing_team(self) -> bool { unsafe { raw::dota_m_CDOTA_BaseNPC_CanBeSeenByAnyOpposingTeam(self.0) != 0 } }
    /// Check FoW to see if an entity is visible.
    ///
    /// VScript: `CDOTA_BaseNPC:CanEntityBeSeenByMyTeam` (`server`)
    pub fn can_entity_be_seen_by_my_team(self, hEntity: Entity) -> bool { unsafe { raw::dota_m_CDOTA_BaseNPC_CanEntityBeSeenByMyTeam(self.0, hEntity.0) != 0 } }
    /// Query if this unit can sell items.
    ///
    /// VScript: `CDOTA_BaseNPC:CanSellItems` (`server`)
    pub fn can_sell_items(self) -> bool { unsafe { raw::dota_m_CDOTA_BaseNPC_CanSellItems(self.0) != 0 } }
    /// Cast an ability immediately.
    ///
    /// VScript: `CDOTA_BaseNPC:CastAbilityImmediately` (`server`)
    pub fn cast_ability_immediately(self, hAbility: Entity, iPlayerIndex: i32) { unsafe { raw::dota_m_CDOTA_BaseNPC_CastAbilityImmediately(self.0, hAbility.0, iPlayerIndex) } }
    /// Cast an ability with no target.
    ///
    /// VScript: `CDOTA_BaseNPC:CastAbilityNoTarget` (`server`)
    pub fn cast_ability_no_target(self, hAbility: Entity, iPlayerIndex: i32) { unsafe { raw::dota_m_CDOTA_BaseNPC_CastAbilityNoTarget(self.0, hAbility.0, iPlayerIndex) } }
    /// Cast an ability on a position.
    ///
    /// VScript: `CDOTA_BaseNPC:CastAbilityOnPosition` (`server`)
    pub fn cast_ability_on_position(self, vPosition: Vec3, hAbility: Entity, iPlayerIndex: i32) { unsafe { raw::dota_m_CDOTA_BaseNPC_CastAbilityOnPosition(self.0, vPosition.x, vPosition.y, vPosition.z, hAbility.0, iPlayerIndex) } }
    /// Cast an ability on a target entity.
    ///
    /// VScript: `CDOTA_BaseNPC:CastAbilityOnTarget` (`server`)
    pub fn cast_ability_on_target(self, hTarget: Entity, hAbility: Entity, iPlayerIndex: i32) { unsafe { raw::dota_m_CDOTA_BaseNPC_CastAbilityOnTarget(self.0, hTarget.0, hAbility.0, iPlayerIndex) } }
    /// Toggle an ability.
    ///
    /// VScript: `CDOTA_BaseNPC:CastAbilityToggle` (`server`)
    pub fn cast_ability_toggle(self, hAbility: Entity, iPlayerIndex: i32) { unsafe { raw::dota_m_CDOTA_BaseNPC_CastAbilityToggle(self.0, hAbility.0, iPlayerIndex) } }
    /// VScript: `CDOTA_BaseNPC:ChangeTeam` (`server`)
    pub fn change_team(self, iTeamNum: i32) { unsafe { raw::dota_m_CDOTA_BaseNPC_ChangeTeam(self.0, iTeamNum) } }
    /// Clear Activity modifiers.
    ///
    /// VScript: `CDOTA_BaseNPC:ClearActivityModifiers` (`server`)
    pub fn clear_activity_modifiers(self) { unsafe { raw::dota_m_CDOTA_BaseNPC_ClearActivityModifiers(self.0) } }
    /// Consume the item, deleting it from the inventory and granting the hero the specified bonuses.
    ///
    /// VScript: `CDOTA_BaseNPC:ConsumeItem` (`server`)
    pub fn consume_item(self, hItem: Entity) { unsafe { raw::dota_m_CDOTA_BaseNPC_ConsumeItem(self.0, hItem.0) } }
    /// VScript: `CDOTA_BaseNPC:DestroyAllSpeechBubbles` (`server`)
    pub fn destroy_all_speech_bubbles(self) { unsafe { raw::dota_m_CDOTA_BaseNPC_DestroyAllSpeechBubbles(self.0) } }
    /// Disassemble the passed item in this unit's inventory.
    ///
    /// VScript: `CDOTA_BaseNPC:DisassembleItem` (`server`)
    pub fn disassemble_item(self, hItem: Entity) { unsafe { raw::dota_m_CDOTA_BaseNPC_DisassembleItem(self.0, hItem.0) } }
    /// Drop an item at a given point.
    ///
    /// VScript: `CDOTA_BaseNPC:DropItemAtPosition` (`server`)
    pub fn drop_item_at_position(self, vDest: Vec3, hItem: Entity) { unsafe { raw::dota_m_CDOTA_BaseNPC_DropItemAtPosition(self.0, vDest.x, vDest.y, vDest.z, hItem.0) } }
    /// Immediately drop a carried item at a given position.
    ///
    /// VScript: `CDOTA_BaseNPC:DropItemAtPositionImmediate` (`server`)
    pub fn drop_item_at_position_immediate(self, hItem: Entity, vPosition: Vec3) { unsafe { raw::dota_m_CDOTA_BaseNPC_DropItemAtPositionImmediate(self.0, hItem.0, vPosition.x, vPosition.y, vPosition.z) } }
    /// Drops the selected item out of this unit's stash.
    ///
    /// VScript: `CDOTA_BaseNPC:EjectItemFromStash` (`server`)
    pub fn eject_item_from_stash(self, hItem: Entity) { unsafe { raw::dota_m_CDOTA_BaseNPC_EjectItemFromStash(self.0, hItem.0) } }
    /// This unit will be set to face the target point.
    ///
    /// VScript: `CDOTA_BaseNPC:FaceTowards` (`server`)
    pub fn face_towards(self, vTarget: Vec3) { unsafe { raw::dota_m_CDOTA_BaseNPC_FaceTowards(self.0, vTarget.x, vTarget.y, vTarget.z) } }
    /// Fade and remove the given gesture activity.
    ///
    /// VScript: `CDOTA_BaseNPC:FadeGesture` (`server`)
    pub fn fade_gesture(self, nActivity: i32) { unsafe { raw::dota_m_CDOTA_BaseNPC_FadeGesture(self.0, nActivity) } }
    /// Retrieve an ability by name from the unit.
    ///
    /// VScript: `CDOTA_BaseNPC:FindAbilityByName` (`both`)
    pub fn find_ability_by_name(self, pAbilityName: &str) -> Entity { Entity(unsafe { raw::dota_m_CDOTA_BaseNPC_FindAbilityByName(self.0, pAbilityName.as_ptr(), pAbilityName.len()) }) }
    /// Get handle to first item in inventory, else nil.
    ///
    /// VScript: `CDOTA_BaseNPC:FindItemInInventory` (`server`)
    pub fn find_item_in_inventory(self, pszItemName: &str) -> Entity { Entity(unsafe { raw::dota_m_CDOTA_BaseNPC_FindItemInInventory(self.0, pszItemName.as_ptr(), pszItemName.len()) }) }
    /// Return a handle to the modifier of the given name if found, else nil (string Name ).
    ///
    /// VScript: `CDOTA_BaseNPC:FindModifierByName` (`server`)
    pub fn find_modifier_by_name(self, pszScriptName: &str) -> Entity { Entity(unsafe { raw::dota_m_CDOTA_BaseNPC_FindModifierByName(self.0, pszScriptName.as_ptr(), pszScriptName.len()) }) }
    /// Return a handle to the modifier of the given name from the passed caster if found, else nil.
    ///
    /// VScript: `CDOTA_BaseNPC:FindModifierByNameAndCaster` (`server`)
    pub fn find_modifier_by_name_and_caster(self, pszScriptName: &str, hCaster: Entity) -> Entity { Entity(unsafe { raw::dota_m_CDOTA_BaseNPC_FindModifierByNameAndCaster(self.0, pszScriptName.as_ptr(), pszScriptName.len(), hCaster.0) }) }
    /// Kill this unit immediately.
    ///
    /// VScript: `CDOTA_BaseNPC:ForceKill` (`server`)
    pub fn force_kill(self, bReincarnate: bool) { unsafe { raw::dota_m_CDOTA_BaseNPC_ForceKill(self.0, if bReincarnate { 1 } else { 0 }) } }
    /// Play an activity once, and then go back to idle.
    ///
    /// VScript: `CDOTA_BaseNPC:ForcePlayActivityOnce` (`server`)
    pub fn force_play_activity_once(self, nActivity: i32) { unsafe { raw::dota_m_CDOTA_BaseNPC_ForcePlayActivityOnce(self.0, nActivity) } }
    /// Retrieve an ability by index from the unit.
    ///
    /// VScript: `CDOTA_BaseNPC:GetAbilityByIndex` (`server`)
    pub fn get_ability_by_index(self, iIndex: i32) -> Entity { Entity(unsafe { raw::dota_m_CDOTA_BaseNPC_GetAbilityByIndex(self.0, iIndex) }) }
    /// VScript: `CDOTA_BaseNPC:GetAbilityCount` (`both`)
    pub fn get_ability_count(self) -> i32 { unsafe { raw::dota_m_CDOTA_BaseNPC_GetAbilityCount(self.0) } }
    /// Gets the range at which this unit will auto-acquire.
    ///
    /// VScript: `CDOTA_BaseNPC:GetAcquisitionRange` (`server`)
    pub fn get_acquisition_range(self) -> f32 { unsafe { raw::dota_m_CDOTA_BaseNPC_GetAcquisitionRange(self.0) } }
    /// Combat involving this creature will have this weight added to the music calcuations.
    ///
    /// VScript: `CDOTA_BaseNPC:GetAdditionalBattleMusicWeight` (`server`)
    pub fn get_additional_battle_music_weight(self) -> f32 { unsafe { raw::dota_m_CDOTA_BaseNPC_GetAdditionalBattleMusicWeight(self.0) } }
    /// Returns this unit's aggro target.
    ///
    /// VScript: `CDOTA_BaseNPC:GetAggroTarget` (`server`)
    pub fn get_aggro_target(self) -> Entity { Entity(unsafe { raw::dota_m_CDOTA_BaseNPC_GetAggroTarget(self.0) }) }
    /// VScript: `CDOTA_BaseNPC:GetAttackAnimationPoint` (`server`)
    pub fn get_attack_animation_point(self) -> f32 { unsafe { raw::dota_m_CDOTA_BaseNPC_GetAttackAnimationPoint(self.0) } }
    /// VScript: `CDOTA_BaseNPC:GetAttackCapability` (`server`)
    pub fn get_attack_capability(self) -> i32 { unsafe { raw::dota_m_CDOTA_BaseNPC_GetAttackCapability(self.0) } }
    /// Returns a random integer between the minimum and maximum base damage of the unit.
    ///
    /// VScript: `CDOTA_BaseNPC:GetAttackDamage` (`server`)
    pub fn get_attack_damage(self) -> i32 { unsafe { raw::dota_m_CDOTA_BaseNPC_GetAttackDamage(self.0) } }
    /// Gets the attack range buffer.
    ///
    /// VScript: `CDOTA_BaseNPC:GetAttackRangeBuffer` (`server`)
    pub fn get_attack_range_buffer(self) -> f32 { unsafe { raw::dota_m_CDOTA_BaseNPC_GetAttackRangeBuffer(self.0) } }
    /// VScript: `CDOTA_BaseNPC:GetAttackSpeed` (`both`)
    pub fn get_attack_speed(self, bIgnoreTempAttackSpeed: bool) -> f32 { unsafe { raw::dota_m_CDOTA_BaseNPC_GetAttackSpeed(self.0, if bIgnoreTempAttackSpeed { 1 } else { 0 }) } }
    /// VScript: `CDOTA_BaseNPC:GetAttackTarget` (`server`)
    pub fn get_attack_target(self) -> Entity { Entity(unsafe { raw::dota_m_CDOTA_BaseNPC_GetAttackTarget(self.0) }) }
    /// VScript: `CDOTA_BaseNPC:GetAttacksPerSecond` (`both`)
    pub fn get_attacks_per_second(self, bIgnoreTempAttackSpeed: bool) -> f32 { unsafe { raw::dota_m_CDOTA_BaseNPC_GetAttacksPerSecond(self.0, if bIgnoreTempAttackSpeed { 1 } else { 0 }) } }
    /// Returns the average value of the minimum and maximum damage values.
    ///
    /// VScript: `CDOTA_BaseNPC:GetAverageTrueAttackDamage` (`server`)
    pub fn get_average_true_attack_damage(self, hTarget: Entity) -> i32 { unsafe { raw::dota_m_CDOTA_BaseNPC_GetAverageTrueAttackDamage(self.0, hTarget.0) } }
    /// VScript: `CDOTA_BaseNPC:GetBaseAttackRange` (`server`)
    pub fn get_base_attack_range(self) -> i32 { unsafe { raw::dota_m_CDOTA_BaseNPC_GetBaseAttackRange(self.0) } }
    /// VScript: `CDOTA_BaseNPC:GetBaseAttackTime` (`both`)
    pub fn get_base_attack_time(self, bIgnoreModifiers: bool) -> f32 { unsafe { raw::dota_m_CDOTA_BaseNPC_GetBaseAttackTime(self.0, if bIgnoreModifiers { 1 } else { 0 }) } }
    /// Get the maximum attack damage of this unit.
    ///
    /// VScript: `CDOTA_BaseNPC:GetBaseDamageMax` (`server`)
    pub fn get_base_damage_max(self) -> i32 { unsafe { raw::dota_m_CDOTA_BaseNPC_GetBaseDamageMax(self.0) } }
    /// Get the minimum attack damage of this unit.
    ///
    /// VScript: `CDOTA_BaseNPC:GetBaseDamageMin` (`server`)
    pub fn get_base_damage_min(self) -> i32 { unsafe { raw::dota_m_CDOTA_BaseNPC_GetBaseDamageMin(self.0) } }
    /// Returns the vision range before modifiers.
    ///
    /// VScript: `CDOTA_BaseNPC:GetBaseDayTimeVisionRange` (`server`)
    pub fn get_base_day_time_vision_range(self) -> i32 { unsafe { raw::dota_m_CDOTA_BaseNPC_GetBaseDayTimeVisionRange(self.0) } }
    /// VScript: `CDOTA_BaseNPC:GetBaseHealthBarOffset` (`server`)
    pub fn get_base_health_bar_offset(self) -> i32 { unsafe { raw::dota_m_CDOTA_BaseNPC_GetBaseHealthBarOffset(self.0) } }
    /// VScript: `CDOTA_BaseNPC:GetBaseHealthRegen` (`server`)
    pub fn get_base_health_regen(self) -> f32 { unsafe { raw::dota_m_CDOTA_BaseNPC_GetBaseHealthRegen(self.0) } }
    /// Returns base magical armor value.
    ///
    /// VScript: `CDOTA_BaseNPC:GetBaseMagicalResistanceValue` (`both`)
    pub fn get_base_magical_resistance_value(self) -> f32 { unsafe { raw::dota_m_CDOTA_BaseNPC_GetBaseMagicalResistanceValue(self.0) } }
    /// Gets the base max health value.
    ///
    /// VScript: `CDOTA_BaseNPC:GetBaseMaxHealth` (`server`)
    pub fn get_base_max_health(self) -> f32 { unsafe { raw::dota_m_CDOTA_BaseNPC_GetBaseMaxHealth(self.0) } }
    /// VScript: `CDOTA_BaseNPC:GetBaseMoveSpeed` (`both`)
    pub fn get_base_move_speed(self) -> f32 { unsafe { raw::dota_m_CDOTA_BaseNPC_GetBaseMoveSpeed(self.0) } }
    /// Returns the vision range after modifiers.
    ///
    /// VScript: `CDOTA_BaseNPC:GetBaseNightTimeVisionRange` (`server`)
    pub fn get_base_night_time_vision_range(self) -> i32 { unsafe { raw::dota_m_CDOTA_BaseNPC_GetBaseNightTimeVisionRange(self.0) } }
    /// This Mana regen is derived from constant bonuses like Basilius.
    ///
    /// VScript: `CDOTA_BaseNPC:GetBonusManaRegen` (`server`)
    pub fn get_bonus_mana_regen(self) -> f32 { unsafe { raw::dota_m_CDOTA_BaseNPC_GetBonusManaRegen(self.0) } }
    /// VScript: `CDOTA_BaseNPC:GetCastPoint` (`server`)
    pub fn get_cast_point(self, bAttack: bool) -> f32 { unsafe { raw::dota_m_CDOTA_BaseNPC_GetCastPoint(self.0, if bAttack { 1 } else { 0 }) } }
    /// VScript: `CDOTA_BaseNPC:GetCastRangeBonus` (`both`)
    pub fn get_cast_range_bonus(self) -> f32 { unsafe { raw::dota_m_CDOTA_BaseNPC_GetCastRangeBonus(self.0) } }
    /// Get clone source (Meepo Prime, if this is a Meepo).
    ///
    /// VScript: `CDOTA_BaseNPC:GetCloneSource` (`server`)
    pub fn get_clone_source(self) -> Entity { Entity(unsafe { raw::dota_m_CDOTA_BaseNPC_GetCloneSource(self.0) }) }
    /// Returns the size of the collision padding around the hull.
    ///
    /// VScript: `CDOTA_BaseNPC:GetCollisionPadding` (`both`)
    pub fn get_collision_padding(self) -> f32 { unsafe { raw::dota_m_CDOTA_BaseNPC_GetCollisionPadding(self.0) } }
    /// VScript: `CDOTA_BaseNPC:GetCooldownReduction` (`both`)
    pub fn get_cooldown_reduction(self) -> f32 { unsafe { raw::dota_m_CDOTA_BaseNPC_GetCooldownReduction(self.0) } }
    /// VScript: `CDOTA_BaseNPC:GetCreationTime` (`server`)
    pub fn get_creation_time(self) -> f32 { unsafe { raw::dota_m_CDOTA_BaseNPC_GetCreationTime(self.0) } }
    /// Get the ability this unit is currently casting.
    ///
    /// VScript: `CDOTA_BaseNPC:GetCurrentActiveAbility` (`server`)
    pub fn get_current_active_ability(self) -> Entity { Entity(unsafe { raw::dota_m_CDOTA_BaseNPC_GetCurrentActiveAbility(self.0) }) }
    /// Gets the current vision range.
    ///
    /// VScript: `CDOTA_BaseNPC:GetCurrentVisionRange` (`both`)
    pub fn get_current_vision_range(self) -> i32 { unsafe { raw::dota_m_CDOTA_BaseNPC_GetCurrentVisionRange(self.0) } }
    /// VScript: `CDOTA_BaseNPC:GetCursorCastTarget` (`server`)
    pub fn get_cursor_cast_target(self) -> Entity { Entity(unsafe { raw::dota_m_CDOTA_BaseNPC_GetCursorCastTarget(self.0) }) }
    /// VScript: `CDOTA_BaseNPC:GetCursorTargetingNothing` (`server`)
    pub fn get_cursor_targeting_nothing(self) -> bool { unsafe { raw::dota_m_CDOTA_BaseNPC_GetCursorTargetingNothing(self.0) != 0 } }
    /// Get the maximum attack damage of this unit.
    ///
    /// VScript: `CDOTA_BaseNPC:GetDamageMax` (`both`)
    pub fn get_damage_max(self) -> i32 { unsafe { raw::dota_m_CDOTA_BaseNPC_GetDamageMax(self.0) } }
    /// Get the minimum attack damage of this unit.
    ///
    /// VScript: `CDOTA_BaseNPC:GetDamageMin` (`both`)
    pub fn get_damage_min(self) -> i32 { unsafe { raw::dota_m_CDOTA_BaseNPC_GetDamageMin(self.0) } }
    /// Returns the vision range after modifiers.
    ///
    /// VScript: `CDOTA_BaseNPC:GetDayTimeVisionRange` (`both`)
    pub fn get_day_time_vision_range(self) -> i32 { unsafe { raw::dota_m_CDOTA_BaseNPC_GetDayTimeVisionRange(self.0) } }
    /// Get the XP bounty on this unit.
    ///
    /// VScript: `CDOTA_BaseNPC:GetDeathXP` (`server`)
    pub fn get_death_xp(self) -> i32 { unsafe { raw::dota_m_CDOTA_BaseNPC_GetDeathXP(self.0) } }
    /// Attack speed expressed as constant value.
    ///
    /// VScript: `CDOTA_BaseNPC:GetDisplayAttackSpeed` (`server`)
    pub fn get_display_attack_speed(self) -> f32 { unsafe { raw::dota_m_CDOTA_BaseNPC_GetDisplayAttackSpeed(self.0) } }
    /// VScript: `CDOTA_BaseNPC:GetEvasion` (`server`)
    pub fn get_evasion(self) -> f32 { unsafe { raw::dota_m_CDOTA_BaseNPC_GetEvasion(self.0) } }
    /// VScript: `CDOTA_BaseNPC:GetForceAttackTarget` (`server`)
    pub fn get_force_attack_target(self) -> Entity { Entity(unsafe { raw::dota_m_CDOTA_BaseNPC_GetForceAttackTarget(self.0) }) }
    /// Get the gold bounty on this unit.
    ///
    /// VScript: `CDOTA_BaseNPC:GetGoldBounty` (`server`)
    pub fn get_gold_bounty(self) -> i32 { unsafe { raw::dota_m_CDOTA_BaseNPC_GetGoldBounty(self.0) } }
    /// VScript: `CDOTA_BaseNPC:GetHasteFactor` (`both`)
    pub fn get_haste_factor(self) -> f32 { unsafe { raw::dota_m_CDOTA_BaseNPC_GetHasteFactor(self.0) } }
    /// Returns integer amount of health missing from max.
    ///
    /// VScript: `CDOTA_BaseNPC:GetHealthDeficit` (`server`)
    pub fn get_health_deficit(self) -> i32 { unsafe { raw::dota_m_CDOTA_BaseNPC_GetHealthDeficit(self.0) } }
    /// Get the current health percent of the unit.
    ///
    /// VScript: `CDOTA_BaseNPC:GetHealthPercent` (`both`)
    pub fn get_health_percent(self) -> i32 { unsafe { raw::dota_m_CDOTA_BaseNPC_GetHealthPercent(self.0) } }
    /// VScript: `CDOTA_BaseNPC:GetHealthRegen` (`server`)
    pub fn get_health_regen(self) -> f32 { unsafe { raw::dota_m_CDOTA_BaseNPC_GetHealthRegen(self.0) } }
    /// Get the collision hull radius of this NPC.
    ///
    /// VScript: `CDOTA_BaseNPC:GetHullRadius` (`both`)
    pub fn get_hull_radius(self) -> f32 { unsafe { raw::dota_m_CDOTA_BaseNPC_GetHullRadius(self.0) } }
    /// Returns speed after all modifiers.
    ///
    /// VScript: `CDOTA_BaseNPC:GetIdealSpeed` (`both`)
    pub fn get_ideal_speed(self) -> f32 { unsafe { raw::dota_m_CDOTA_BaseNPC_GetIdealSpeed(self.0) } }
    /// Returns speed after all modifiers, but excluding those that reduce speed.
    ///
    /// VScript: `CDOTA_BaseNPC:GetIdealSpeedNoSlows` (`both`)
    pub fn get_ideal_speed_no_slows(self) -> f32 { unsafe { raw::dota_m_CDOTA_BaseNPC_GetIdealSpeedNoSlows(self.0) } }
    /// VScript: `CDOTA_BaseNPC:GetIncreasedAttackSpeed` (`both`)
    pub fn get_increased_attack_speed(self, bIgnoreTempAttackSpeed: bool) -> f32 { unsafe { raw::dota_m_CDOTA_BaseNPC_GetIncreasedAttackSpeed(self.0, if bIgnoreTempAttackSpeed { 1 } else { 0 }) } }
    /// Returns the initial waypoint goal for this NPC.
    ///
    /// VScript: `CDOTA_BaseNPC:GetInitialGoalEntity` (`server`)
    pub fn get_initial_goal_entity(self) -> Entity { Entity(unsafe { raw::dota_m_CDOTA_BaseNPC_GetInitialGoalEntity(self.0) }) }
    /// Returns nth item in inventory slot (index is zero based).
    ///
    /// VScript: `CDOTA_BaseNPC:GetItemInSlot` (`server`)
    pub fn get_item_in_slot(self, i: i32) -> Entity { Entity(unsafe { raw::dota_m_CDOTA_BaseNPC_GetItemInSlot(self.0, i) }) }
    /// VScript: `CDOTA_BaseNPC:GetLastAttackTime` (`server`)
    pub fn get_last_attack_time(self) -> f32 { unsafe { raw::dota_m_CDOTA_BaseNPC_GetLastAttackTime(self.0) } }
    /// Get the last time this NPC took damage.
    ///
    /// VScript: `CDOTA_BaseNPC:GetLastDamageTime` (`server`)
    pub fn get_last_damage_time(self) -> f32 { unsafe { raw::dota_m_CDOTA_BaseNPC_GetLastDamageTime(self.0) } }
    /// Get the last game time that this unit switched to/from idle state.
    ///
    /// VScript: `CDOTA_BaseNPC:GetLastIdleChangeTime` (`server`)
    pub fn get_last_idle_change_time(self) -> f32 { unsafe { raw::dota_m_CDOTA_BaseNPC_GetLastIdleChangeTime(self.0) } }
    /// Returns the level of this unit.
    ///
    /// VScript: `CDOTA_BaseNPC:GetLevel` (`both`)
    pub fn get_level(self) -> i32 { unsafe { raw::dota_m_CDOTA_BaseNPC_GetLevel(self.0) } }
    /// Returns the player ID of the controlling player.
    ///
    /// VScript: `CDOTA_BaseNPC:GetMainControllingPlayer` (`server`)
    pub fn get_main_controlling_player(self) -> i32 { unsafe { raw::dota_m_CDOTA_BaseNPC_GetMainControllingPlayer(self.0) } }
    /// Get the mana on this unit.
    ///
    /// VScript: `CDOTA_BaseNPC:GetMana` (`both`)
    pub fn get_mana(self) -> f32 { unsafe { raw::dota_m_CDOTA_BaseNPC_GetMana(self.0) } }
    /// Get the percent of mana remaining.
    ///
    /// VScript: `CDOTA_BaseNPC:GetManaPercent` (`server`)
    pub fn get_mana_percent(self) -> i32 { unsafe { raw::dota_m_CDOTA_BaseNPC_GetManaPercent(self.0) } }
    /// VScript: `CDOTA_BaseNPC:GetManaRegen` (`both`)
    pub fn get_mana_regen(self) -> f32 { unsafe { raw::dota_m_CDOTA_BaseNPC_GetManaRegen(self.0) } }
    /// Get the maximum mana of this unit.
    ///
    /// VScript: `CDOTA_BaseNPC:GetMaxMana` (`both`)
    pub fn get_max_mana(self) -> f32 { unsafe { raw::dota_m_CDOTA_BaseNPC_GetMaxMana(self.0) } }
    /// Get the maximum gold bounty for this unit.
    ///
    /// VScript: `CDOTA_BaseNPC:GetMaximumGoldBounty` (`server`)
    pub fn get_maximum_gold_bounty(self) -> i32 { unsafe { raw::dota_m_CDOTA_BaseNPC_GetMaximumGoldBounty(self.0) } }
    /// Get the minimum gold bounty for this unit.
    ///
    /// VScript: `CDOTA_BaseNPC:GetMinimumGoldBounty` (`server`)
    pub fn get_minimum_gold_bounty(self) -> i32 { unsafe { raw::dota_m_CDOTA_BaseNPC_GetMinimumGoldBounty(self.0) } }
    /// VScript: `CDOTA_BaseNPC:GetModelRadius` (`both`)
    pub fn get_model_radius(self) -> f32 { unsafe { raw::dota_m_CDOTA_BaseNPC_GetModelRadius(self.0) } }
    /// How many modifiers does this unit have?
    ///
    /// VScript: `CDOTA_BaseNPC:GetModifierCount` (`server`)
    pub fn get_modifier_count(self) -> i32 { unsafe { raw::dota_m_CDOTA_BaseNPC_GetModifierCount(self.0) } }
    /// Gets the stack count of a given modifier.
    ///
    /// VScript: `CDOTA_BaseNPC:GetModifierStackCount` (`both`)
    pub fn get_modifier_stack_count(self, pszScriptName: &str, hCaster: Entity) -> i32 { unsafe { raw::dota_m_CDOTA_BaseNPC_GetModifierStackCount(self.0, pszScriptName.as_ptr(), pszScriptName.len(), hCaster.0) } }
    /// VScript: `CDOTA_BaseNPC:GetMoveSpeedModifier` (`both`)
    pub fn get_move_speed_modifier(self, flBaseSpeed: f32, bReturnUnslowed: bool) -> f32 { unsafe { raw::dota_m_CDOTA_BaseNPC_GetMoveSpeedModifier(self.0, flBaseSpeed, if bReturnUnslowed { 1 } else { 0 }) } }
    /// Set whether this NPC is required to reach each goal entity, rather than being allowed to unkink their path.
    ///
    /// VScript: `CDOTA_BaseNPC:GetMustReachEachGoalEntity` (`server`)
    pub fn get_must_reach_each_goal_entity(self) -> bool { unsafe { raw::dota_m_CDOTA_BaseNPC_GetMustReachEachGoalEntity(self.0) != 0 } }
    /// If set to true, we will never attempt to move this unit to clear space, even when it unphases.
    ///
    /// VScript: `CDOTA_BaseNPC:GetNeverMoveToClearSpace` (`server`)
    pub fn get_never_move_to_clear_space(self) -> bool { unsafe { raw::dota_m_CDOTA_BaseNPC_GetNeverMoveToClearSpace(self.0) != 0 } }
    /// Returns the vision range after modifiers.
    ///
    /// VScript: `CDOTA_BaseNPC:GetNightTimeVisionRange` (`both`)
    pub fn get_night_time_vision_range(self) -> i32 { unsafe { raw::dota_m_CDOTA_BaseNPC_GetNightTimeVisionRange(self.0) } }
    /// VScript: `CDOTA_BaseNPC:GetOpposingTeamNumber` (`both`)
    pub fn get_opposing_team_number(self) -> i32 { unsafe { raw::dota_m_CDOTA_BaseNPC_GetOpposingTeamNumber(self.0) } }
    /// Get the collision hull radius (including padding) of this NPC.
    ///
    /// VScript: `CDOTA_BaseNPC:GetPaddedCollisionRadius` (`both`)
    pub fn get_padded_collision_radius(self) -> f32 { unsafe { raw::dota_m_CDOTA_BaseNPC_GetPaddedCollisionRadius(self.0) } }
    /// Returns base physical armor value.
    ///
    /// VScript: `CDOTA_BaseNPC:GetPhysicalArmorBaseValue` (`both`)
    pub fn get_physical_armor_base_value(self) -> f32 { unsafe { raw::dota_m_CDOTA_BaseNPC_GetPhysicalArmorBaseValue(self.0) } }
    /// Returns current physical armor value.
    ///
    /// VScript: `CDOTA_BaseNPC:GetPhysicalArmorValue` (`both`)
    pub fn get_physical_armor_value(self, bIgnoreBase: bool) -> f32 { unsafe { raw::dota_m_CDOTA_BaseNPC_GetPhysicalArmorValue(self.0, if bIgnoreBase { 1 } else { 0 }) } }
    /// Returns the player that owns this unit.
    ///
    /// VScript: `CDOTA_BaseNPC:GetPlayerOwner` (`server`)
    pub fn get_player_owner(self) -> Entity { Entity(unsafe { raw::dota_m_CDOTA_BaseNPC_GetPlayerOwner(self.0) }) }
    /// Get the owner player ID for this unit.
    ///
    /// VScript: `CDOTA_BaseNPC:GetPlayerOwnerID` (`both`)
    pub fn get_player_owner_id(self) -> i32 { unsafe { raw::dota_m_CDOTA_BaseNPC_GetPlayerOwnerID(self.0) } }
    /// VScript: `CDOTA_BaseNPC:GetProjectileSpeed` (`server`)
    pub fn get_projectile_speed(self) -> i32 { unsafe { raw::dota_m_CDOTA_BaseNPC_GetProjectileSpeed(self.0) } }
    /// VScript: `CDOTA_BaseNPC:GetRangeToUnit` (`server`)
    pub fn get_range_to_unit(self, hNPC: Entity) -> f32 { unsafe { raw::dota_m_CDOTA_BaseNPC_GetRangeToUnit(self.0, hNPC.0) } }
    /// VScript: `CDOTA_BaseNPC:GetRemainingPathLength` (`server`)
    pub fn get_remaining_path_length(self) -> f32 { unsafe { raw::dota_m_CDOTA_BaseNPC_GetRemainingPathLength(self.0) } }
    /// VScript: `CDOTA_BaseNPC:GetSecondsPerAttack` (`both`)
    pub fn get_seconds_per_attack(self, bIgnoreTempAttackSpeed: bool) -> f32 { unsafe { raw::dota_m_CDOTA_BaseNPC_GetSecondsPerAttack(self.0, if bIgnoreTempAttackSpeed { 1 } else { 0 }) } }
    /// VScript: `CDOTA_BaseNPC:GetSpellAmplification` (`server`)
    pub fn get_spell_amplification(self, bBaseOnly: bool) -> f32 { unsafe { raw::dota_m_CDOTA_BaseNPC_GetSpellAmplification(self.0, if bBaseOnly { 1 } else { 0 }) } }
    /// VScript: `CDOTA_BaseNPC:GetStatusResistance` (`server`)
    pub fn get_status_resistance(self) -> f32 { unsafe { raw::dota_m_CDOTA_BaseNPC_GetStatusResistance(self.0) } }
    /// Get how much gold has been spent on ability upgrades.
    ///
    /// VScript: `CDOTA_BaseNPC:GetTotalPurchasedUpgradeGoldCost` (`both`)
    pub fn get_total_purchased_upgrade_gold_cost(self) -> i32 { unsafe { raw::dota_m_CDOTA_BaseNPC_GetTotalPurchasedUpgradeGoldCost(self.0) } }
    /// Give mana to this unit, this can be used for mana gained by abilities or item usage.
    ///
    /// VScript: `CDOTA_BaseNPC:GiveMana` (`server`)
    pub fn give_mana(self, flMana: f32) { unsafe { raw::dota_m_CDOTA_BaseNPC_GiveMana(self.0, flMana) } }
    /// See whether this unit has an ability by name.
    ///
    /// VScript: `CDOTA_BaseNPC:HasAbility` (`server`)
    pub fn has_ability(self, pszAbilityName: &str) -> bool { unsafe { raw::dota_m_CDOTA_BaseNPC_HasAbility(self.0, pszAbilityName.as_ptr(), pszAbilityName.len()) != 0 } }
    /// VScript: `CDOTA_BaseNPC:HasAnyActiveAbilities` (`server`)
    pub fn has_any_active_abilities(self) -> bool { unsafe { raw::dota_m_CDOTA_BaseNPC_HasAnyActiveAbilities(self.0) != 0 } }
    /// VScript: `CDOTA_BaseNPC:HasAttackCapability` (`both`)
    pub fn has_attack_capability(self) -> bool { unsafe { raw::dota_m_CDOTA_BaseNPC_HasAttackCapability(self.0) != 0 } }
    /// VScript: `CDOTA_BaseNPC:HasFlyMovementCapability` (`both`)
    pub fn has_fly_movement_capability(self) -> bool { unsafe { raw::dota_m_CDOTA_BaseNPC_HasFlyMovementCapability(self.0) != 0 } }
    /// VScript: `CDOTA_BaseNPC:HasFlyingVision` (`both`)
    pub fn has_flying_vision(self) -> bool { unsafe { raw::dota_m_CDOTA_BaseNPC_HasFlyingVision(self.0) != 0 } }
    /// VScript: `CDOTA_BaseNPC:HasGroundMovementCapability` (`both`)
    pub fn has_ground_movement_capability(self) -> bool { unsafe { raw::dota_m_CDOTA_BaseNPC_HasGroundMovementCapability(self.0) != 0 } }
    /// Does this unit have an inventory.
    ///
    /// VScript: `CDOTA_BaseNPC:HasInventory` (`server`)
    pub fn has_inventory(self) -> bool { unsafe { raw::dota_m_CDOTA_BaseNPC_HasInventory(self.0) != 0 } }
    /// See whether this unit has an item by name.
    ///
    /// VScript: `CDOTA_BaseNPC:HasItemInInventory` (`both`)
    pub fn has_item_in_inventory(self, pItemName: &str) -> bool { unsafe { raw::dota_m_CDOTA_BaseNPC_HasItemInInventory(self.0, pItemName.as_ptr(), pItemName.len()) != 0 } }
    /// Sees if this unit has a given modifier.
    ///
    /// VScript: `CDOTA_BaseNPC:HasModifier` (`both`)
    pub fn has_modifier(self, pszScriptName: &str) -> bool { unsafe { raw::dota_m_CDOTA_BaseNPC_HasModifier(self.0, pszScriptName.as_ptr(), pszScriptName.len()) != 0 } }
    /// VScript: `CDOTA_BaseNPC:HasMovementCapability` (`both`)
    pub fn has_movement_capability(self) -> bool { unsafe { raw::dota_m_CDOTA_BaseNPC_HasMovementCapability(self.0) != 0 } }
    /// VScript: `CDOTA_BaseNPC:HasScepter` (`both`)
    pub fn has_scepter(self) -> bool { unsafe { raw::dota_m_CDOTA_BaseNPC_HasScepter(self.0) != 0 } }
    /// Heal this unit.
    ///
    /// VScript: `CDOTA_BaseNPC:Heal` (`server`)
    pub fn heal(self, flAmount: f32, hInflictor: Entity) { unsafe { raw::dota_m_CDOTA_BaseNPC_Heal(self.0, flAmount, hInflictor.0) } }
    /// Heal this unit (with more parameters).
    ///
    /// VScript: `CDOTA_BaseNPC:HealWithParams` (`server`)
    pub fn heal_with_params(self, flAmount: f32, hInflictor: Entity, bLifesteal: bool, bAmplify: bool, hSource: Entity, bSpellLifesteal: bool) { unsafe { raw::dota_m_CDOTA_BaseNPC_HealWithParams(self.0, flAmount, hInflictor.0, if bLifesteal { 1 } else { 0 }, if bAmplify { 1 } else { 0 }, hSource.0, if bSpellLifesteal { 1 } else { 0 }) } }
    /// Hold position.
    ///
    /// VScript: `CDOTA_BaseNPC:Hold` (`server`)
    pub fn hold(self) { unsafe { raw::dota_m_CDOTA_BaseNPC_Hold(self.0) } }
    /// VScript: `CDOTA_BaseNPC:Interrupt` (`server`)
    pub fn interrupt(self) { unsafe { raw::dota_m_CDOTA_BaseNPC_Interrupt(self.0) } }
    /// VScript: `CDOTA_BaseNPC:InterruptChannel` (`server`)
    pub fn interrupt_channel(self) { unsafe { raw::dota_m_CDOTA_BaseNPC_InterruptChannel(self.0) } }
    /// VScript: `CDOTA_BaseNPC:InterruptMotionControllers` (`server`)
    pub fn interrupt_motion_controllers(self, bFindClearSpace: bool) { unsafe { raw::dota_m_CDOTA_BaseNPC_InterruptMotionControllers(self.0, if bFindClearSpace { 1 } else { 0 }) } }
    /// VScript: `CDOTA_BaseNPC:IsAbilitySlotReserved`
    pub fn is_ability_slot_reserved(self, iIndex: i32) -> bool { unsafe { raw::dota_m_CDOTA_BaseNPC_IsAbilitySlotReserved(self.0, iIndex) != 0 } }
    /// Is this unit an Ancient?
    ///
    /// VScript: `CDOTA_BaseNPC:IsAncient` (`both`)
    pub fn is_ancient(self) -> bool { unsafe { raw::dota_m_CDOTA_BaseNPC_IsAncient(self.0) != 0 } }
    /// VScript: `CDOTA_BaseNPC:IsAttackImmune` (`both`)
    pub fn is_attack_immune(self) -> bool { unsafe { raw::dota_m_CDOTA_BaseNPC_IsAttackImmune(self.0) != 0 } }
    /// VScript: `CDOTA_BaseNPC:IsAttacking` (`server`)
    pub fn is_attacking(self) -> bool { unsafe { raw::dota_m_CDOTA_BaseNPC_IsAttacking(self.0) != 0 } }
    /// VScript: `CDOTA_BaseNPC:IsAttackingEntity` (`server`)
    pub fn is_attacking_entity(self, hEntity: Entity) -> bool { unsafe { raw::dota_m_CDOTA_BaseNPC_IsAttackingEntity(self.0, hEntity.0) != 0 } }
    /// Is this unit a Barracks?
    ///
    /// VScript: `CDOTA_BaseNPC:IsBarracks` (`both`)
    pub fn is_barracks(self) -> bool { unsafe { raw::dota_m_CDOTA_BaseNPC_IsBarracks(self.0) != 0 } }
    /// VScript: `CDOTA_BaseNPC:IsBlind` (`both`)
    pub fn is_blind(self) -> bool { unsafe { raw::dota_m_CDOTA_BaseNPC_IsBlind(self.0) != 0 } }
    /// VScript: `CDOTA_BaseNPC:IsBlockDisabled` (`server`)
    pub fn is_block_disabled(self) -> bool { unsafe { raw::dota_m_CDOTA_BaseNPC_IsBlockDisabled(self.0) != 0 } }
    /// Is this unit a boss?
    ///
    /// VScript: `CDOTA_BaseNPC:IsBoss` (`both`)
    pub fn is_boss(self) -> bool { unsafe { raw::dota_m_CDOTA_BaseNPC_IsBoss(self.0) != 0 } }
    /// Is this unit a Boss Creature? (used by custom games).
    ///
    /// VScript: `CDOTA_BaseNPC:IsBossCreature` (`server`)
    pub fn is_boss_creature(self) -> bool { unsafe { raw::dota_m_CDOTA_BaseNPC_IsBossCreature(self.0) != 0 } }
    /// Is this unit a building?
    ///
    /// VScript: `CDOTA_BaseNPC:IsBuilding` (`both`)
    pub fn is_building(self) -> bool { unsafe { raw::dota_m_CDOTA_BaseNPC_IsBuilding(self.0) != 0 } }
    /// Is this unit currently channeling a spell?
    ///
    /// VScript: `CDOTA_BaseNPC:IsChanneling` (`server`)
    pub fn is_channeling(self) -> bool { unsafe { raw::dota_m_CDOTA_BaseNPC_IsChanneling(self.0) != 0 } }
    /// Is this unit a clone? (Meepo).
    ///
    /// VScript: `CDOTA_BaseNPC:IsClone` (`server`)
    pub fn is_clone(self) -> bool { unsafe { raw::dota_m_CDOTA_BaseNPC_IsClone(self.0) != 0 } }
    /// VScript: `CDOTA_BaseNPC:IsCommandRestricted` (`both`)
    pub fn is_command_restricted(self) -> bool { unsafe { raw::dota_m_CDOTA_BaseNPC_IsCommandRestricted(self.0) != 0 } }
    /// Is this unit a considered a hero for targeting purposes?
    ///
    /// VScript: `CDOTA_BaseNPC:IsConsideredHero` (`both`)
    pub fn is_considered_hero(self) -> bool { unsafe { raw::dota_m_CDOTA_BaseNPC_IsConsideredHero(self.0) != 0 } }
    /// Is this unit controlled by any non-bot player?
    ///
    /// VScript: `CDOTA_BaseNPC:IsControllableByAnyPlayer` (`both`)
    pub fn is_controllable_by_any_player(self) -> bool { unsafe { raw::dota_m_CDOTA_BaseNPC_IsControllableByAnyPlayer(self.0) != 0 } }
    /// Is this unit a courier?
    ///
    /// VScript: `CDOTA_BaseNPC:IsCourier` (`both`)
    pub fn is_courier(self) -> bool { unsafe { raw::dota_m_CDOTA_BaseNPC_IsCourier(self.0) != 0 } }
    /// Is this a Creature type NPC?
    ///
    /// VScript: `CDOTA_BaseNPC:IsCreature` (`both`)
    pub fn is_creature(self) -> bool { unsafe { raw::dota_m_CDOTA_BaseNPC_IsCreature(self.0) != 0 } }
    /// Is this unit a creep?
    ///
    /// VScript: `CDOTA_BaseNPC:IsCreep` (`both`)
    pub fn is_creep(self) -> bool { unsafe { raw::dota_m_CDOTA_BaseNPC_IsCreep(self.0) != 0 } }
    /// Is this unit a creep hero?
    ///
    /// VScript: `CDOTA_BaseNPC:IsCreepHero` (`both`)
    pub fn is_creep_hero(self) -> bool { unsafe { raw::dota_m_CDOTA_BaseNPC_IsCreepHero(self.0) != 0 } }
    /// VScript: `CDOTA_BaseNPC:IsCurrentlyHorizontalMotionControlled` (`server`)
    pub fn is_currently_horizontal_motion_controlled(self) -> bool { unsafe { raw::dota_m_CDOTA_BaseNPC_IsCurrentlyHorizontalMotionControlled(self.0) != 0 } }
    /// VScript: `CDOTA_BaseNPC:IsCurrentlyVerticalMotionControlled` (`server`)
    pub fn is_currently_vertical_motion_controlled(self) -> bool { unsafe { raw::dota_m_CDOTA_BaseNPC_IsCurrentlyVerticalMotionControlled(self.0) != 0 } }
    /// VScript: `CDOTA_BaseNPC:IsDebuffImmune` (`both`)
    pub fn is_debuff_immune(self) -> bool { unsafe { raw::dota_m_CDOTA_BaseNPC_IsDebuffImmune(self.0) != 0 } }
    /// VScript: `CDOTA_BaseNPC:IsDisarmed` (`both`)
    pub fn is_disarmed(self) -> bool { unsafe { raw::dota_m_CDOTA_BaseNPC_IsDisarmed(self.0) != 0 } }
    /// VScript: `CDOTA_BaseNPC:IsDominated` (`both`)
    pub fn is_dominated(self) -> bool { unsafe { raw::dota_m_CDOTA_BaseNPC_IsDominated(self.0) != 0 } }
    /// VScript: `CDOTA_BaseNPC:IsEvadeDisabled` (`both`)
    pub fn is_evade_disabled(self) -> bool { unsafe { raw::dota_m_CDOTA_BaseNPC_IsEvadeDisabled(self.0) != 0 } }
    /// VScript: `CDOTA_BaseNPC:IsFeared` (`both`)
    pub fn is_feared(self) -> bool { unsafe { raw::dota_m_CDOTA_BaseNPC_IsFeared(self.0) != 0 } }
    /// Is this unit an Ancient?
    ///
    /// VScript: `CDOTA_BaseNPC:IsFort` (`both`)
    pub fn is_fort(self) -> bool { unsafe { raw::dota_m_CDOTA_BaseNPC_IsFort(self.0) != 0 } }
    /// VScript: `CDOTA_BaseNPC:IsFrozen` (`both`)
    pub fn is_frozen(self) -> bool { unsafe { raw::dota_m_CDOTA_BaseNPC_IsFrozen(self.0) != 0 } }
    /// Is this a hero or hero illusion?
    ///
    /// VScript: `CDOTA_BaseNPC:IsHero` (`both`)
    pub fn is_hero(self) -> bool { unsafe { raw::dota_m_CDOTA_BaseNPC_IsHero(self.0) != 0 } }
    /// Is this a Hero Ward?
    ///
    /// VScript: `CDOTA_BaseNPC:IsHeroWard` (`server`)
    pub fn is_hero_ward(self) -> bool { unsafe { raw::dota_m_CDOTA_BaseNPC_IsHeroWard(self.0) != 0 } }
    /// VScript: `CDOTA_BaseNPC:IsHexed` (`both`)
    pub fn is_hexed(self) -> bool { unsafe { raw::dota_m_CDOTA_BaseNPC_IsHexed(self.0) != 0 } }
    /// Is this creature currently idle?
    ///
    /// VScript: `CDOTA_BaseNPC:IsIdle` (`server`)
    pub fn is_idle(self) -> bool { unsafe { raw::dota_m_CDOTA_BaseNPC_IsIdle(self.0) != 0 } }
    /// VScript: `CDOTA_BaseNPC:IsIllusion` (`both`)
    pub fn is_illusion(self) -> bool { unsafe { raw::dota_m_CDOTA_BaseNPC_IsIllusion(self.0) != 0 } }
    /// Ask whether this unit is in range of the specified shop.
    ///
    /// VScript: `CDOTA_BaseNPC:IsInRangeOfShop` (`server`)
    pub fn is_in_range_of_shop(self, nShopType: i32, bPhysical: bool) -> bool { unsafe { raw::dota_m_CDOTA_BaseNPC_IsInRangeOfShop(self.0, nShopType, if bPhysical { 1 } else { 0 }) != 0 } }
    /// VScript: `CDOTA_BaseNPC:IsInvisible` (`both`)
    pub fn is_invisible(self) -> bool { unsafe { raw::dota_m_CDOTA_BaseNPC_IsInvisible(self.0) != 0 } }
    /// VScript: `CDOTA_BaseNPC:IsInvulnerable` (`both`)
    pub fn is_invulnerable(self) -> bool { unsafe { raw::dota_m_CDOTA_BaseNPC_IsInvulnerable(self.0) != 0 } }
    /// VScript: `CDOTA_BaseNPC:IsLowAttackPriority` (`both`)
    pub fn is_low_attack_priority(self) -> bool { unsafe { raw::dota_m_CDOTA_BaseNPC_IsLowAttackPriority(self.0) != 0 } }
    /// VScript: `CDOTA_BaseNPC:IsMagicImmune` (`both`)
    pub fn is_magic_immune(self) -> bool { unsafe { raw::dota_m_CDOTA_BaseNPC_IsMagicImmune(self.0) != 0 } }
    /// VScript: `CDOTA_BaseNPC:IsMovementImpaired` (`server`)
    pub fn is_movement_impaired(self) -> bool { unsafe { raw::dota_m_CDOTA_BaseNPC_IsMovementImpaired(self.0) != 0 } }
    /// Is this unit moving?
    ///
    /// VScript: `CDOTA_BaseNPC:IsMoving` (`both`)
    pub fn is_moving(self) -> bool { unsafe { raw::dota_m_CDOTA_BaseNPC_IsMoving(self.0) != 0 } }
    /// VScript: `CDOTA_BaseNPC:IsMuted` (`both`)
    pub fn is_muted(self) -> bool { unsafe { raw::dota_m_CDOTA_BaseNPC_IsMuted(self.0) != 0 } }
    /// Is this a neutral?
    ///
    /// VScript: `CDOTA_BaseNPC:IsNeutralUnitType` (`both`)
    pub fn is_neutral_unit_type(self) -> bool { unsafe { raw::dota_m_CDOTA_BaseNPC_IsNeutralUnitType(self.0) != 0 } }
    /// VScript: `CDOTA_BaseNPC:IsNightmared` (`both`)
    pub fn is_nightmared(self) -> bool { unsafe { raw::dota_m_CDOTA_BaseNPC_IsNightmared(self.0) != 0 } }
    /// VScript: `CDOTA_BaseNPC:IsOpposingTeam` (`server`)
    pub fn is_opposing_team(self, nTeam: i32) -> bool { unsafe { raw::dota_m_CDOTA_BaseNPC_IsOpposingTeam(self.0, nTeam) != 0 } }
    /// Is this unit a ward-type unit?
    ///
    /// VScript: `CDOTA_BaseNPC:IsOther` (`both`)
    pub fn is_other(self) -> bool { unsafe { raw::dota_m_CDOTA_BaseNPC_IsOther(self.0) != 0 } }
    /// VScript: `CDOTA_BaseNPC:IsOutOfGame` (`both`)
    pub fn is_out_of_game(self) -> bool { unsafe { raw::dota_m_CDOTA_BaseNPC_IsOutOfGame(self.0) != 0 } }
    /// Is this unit owned by any non-bot player?
    ///
    /// VScript: `CDOTA_BaseNPC:IsOwnedByAnyPlayer` (`both`)
    pub fn is_owned_by_any_player(self) -> bool { unsafe { raw::dota_m_CDOTA_BaseNPC_IsOwnedByAnyPlayer(self.0) != 0 } }
    /// Is this a phantom unit?
    ///
    /// VScript: `CDOTA_BaseNPC:IsPhantom` (`both`)
    pub fn is_phantom(self) -> bool { unsafe { raw::dota_m_CDOTA_BaseNPC_IsPhantom(self.0) != 0 } }
    /// VScript: `CDOTA_BaseNPC:IsPhantomBlocker` (`server`)
    pub fn is_phantom_blocker(self) -> bool { unsafe { raw::dota_m_CDOTA_BaseNPC_IsPhantomBlocker(self.0) != 0 } }
    /// VScript: `CDOTA_BaseNPC:IsPhased` (`server`)
    pub fn is_phased(self) -> bool { unsafe { raw::dota_m_CDOTA_BaseNPC_IsPhased(self.0) != 0 } }
    /// VScript: `CDOTA_BaseNPC:IsPositionInRange` (`server`)
    pub fn is_position_in_range(self, vPosition: Vec3, flRange: f32) -> bool { unsafe { raw::dota_m_CDOTA_BaseNPC_IsPositionInRange(self.0, vPosition.x, vPosition.y, vPosition.z, flRange) != 0 } }
    /// Is this unit a ranged attacker?
    ///
    /// VScript: `CDOTA_BaseNPC:IsRangedAttacker` (`both`)
    pub fn is_ranged_attacker(self) -> bool { unsafe { raw::dota_m_CDOTA_BaseNPC_IsRangedAttacker(self.0) != 0 } }
    /// Is this a real hero?
    ///
    /// VScript: `CDOTA_BaseNPC:IsRealHero` (`both`)
    pub fn is_real_hero(self) -> bool { unsafe { raw::dota_m_CDOTA_BaseNPC_IsRealHero(self.0) != 0 } }
    /// VScript: `CDOTA_BaseNPC:IsReincarnating` (`server`)
    pub fn is_reincarnating(self) -> bool { unsafe { raw::dota_m_CDOTA_BaseNPC_IsReincarnating(self.0) != 0 } }
    /// VScript: `CDOTA_BaseNPC:IsRooted` (`both`)
    pub fn is_rooted(self) -> bool { unsafe { raw::dota_m_CDOTA_BaseNPC_IsRooted(self.0) != 0 } }
    /// Is this a shrine?
    ///
    /// VScript: `CDOTA_BaseNPC:IsShrine` (`server`)
    pub fn is_shrine(self) -> bool { unsafe { raw::dota_m_CDOTA_BaseNPC_IsShrine(self.0) != 0 } }
    /// VScript: `CDOTA_BaseNPC:IsSilenced` (`both`)
    pub fn is_silenced(self) -> bool { unsafe { raw::dota_m_CDOTA_BaseNPC_IsSilenced(self.0) != 0 } }
    /// VScript: `CDOTA_BaseNPC:IsSpeciallyDeniable` (`both`)
    pub fn is_specially_deniable(self) -> bool { unsafe { raw::dota_m_CDOTA_BaseNPC_IsSpeciallyDeniable(self.0) != 0 } }
    /// VScript: `CDOTA_BaseNPC:IsSpeciallyUndeniable` (`both`)
    pub fn is_specially_undeniable(self) -> bool { unsafe { raw::dota_m_CDOTA_BaseNPC_IsSpeciallyUndeniable(self.0) != 0 } }
    /// VScript: `CDOTA_BaseNPC:IsStrongIllusion` (`both`)
    pub fn is_strong_illusion(self) -> bool { unsafe { raw::dota_m_CDOTA_BaseNPC_IsStrongIllusion(self.0) != 0 } }
    /// VScript: `CDOTA_BaseNPC:IsStunned` (`both`)
    pub fn is_stunned(self) -> bool { unsafe { raw::dota_m_CDOTA_BaseNPC_IsStunned(self.0) != 0 } }
    /// Is this unit summoned?
    ///
    /// VScript: `CDOTA_BaseNPC:IsSummoned` (`both`)
    pub fn is_summoned(self) -> bool { unsafe { raw::dota_m_CDOTA_BaseNPC_IsSummoned(self.0) != 0 } }
    /// VScript: `CDOTA_BaseNPC:IsTaunted` (`both`)
    pub fn is_taunted(self) -> bool { unsafe { raw::dota_m_CDOTA_BaseNPC_IsTaunted(self.0) != 0 } }
    /// VScript: `CDOTA_BaseNPC:IsTempestDouble` (`server`)
    pub fn is_tempest_double(self) -> bool { unsafe { raw::dota_m_CDOTA_BaseNPC_IsTempestDouble(self.0) != 0 } }
    /// Is this a tower?
    ///
    /// VScript: `CDOTA_BaseNPC:IsTower` (`both`)
    pub fn is_tower(self) -> bool { unsafe { raw::dota_m_CDOTA_BaseNPC_IsTower(self.0) != 0 } }
    /// VScript: `CDOTA_BaseNPC:IsUnableToMiss` (`server`)
    pub fn is_unable_to_miss(self) -> bool { unsafe { raw::dota_m_CDOTA_BaseNPC_IsUnableToMiss(self.0) != 0 } }
    /// VScript: `CDOTA_BaseNPC:IsUnselectable` (`both`)
    pub fn is_unselectable(self) -> bool { unsafe { raw::dota_m_CDOTA_BaseNPC_IsUnselectable(self.0) != 0 } }
    /// VScript: `CDOTA_BaseNPC:IsUntargetableFrom` (`both`)
    pub fn is_untargetable_from(self, pTargettingSource: Entity) -> bool { unsafe { raw::dota_m_CDOTA_BaseNPC_IsUntargetableFrom(self.0, pTargettingSource.0) != 0 } }
    /// Is this a Ward?
    ///
    /// VScript: `CDOTA_BaseNPC:IsWard` (`server`)
    pub fn is_ward(self) -> bool { unsafe { raw::dota_m_CDOTA_BaseNPC_IsWard(self.0) != 0 } }
    /// Is this entity an Undying Zombie?
    ///
    /// VScript: `CDOTA_BaseNPC:IsZombie` (`server`)
    pub fn is_zombie(self) -> bool { unsafe { raw::dota_m_CDOTA_BaseNPC_IsZombie(self.0) != 0 } }
    /// VScript: `CDOTA_BaseNPC:MakeIllusion` (`server`)
    pub fn make_illusion(self) { unsafe { raw::dota_m_CDOTA_BaseNPC_MakeIllusion(self.0) } }
    /// VScript: `CDOTA_BaseNPC:MakePhantomBlocker` (`server`)
    pub fn make_phantom_blocker(self) { unsafe { raw::dota_m_CDOTA_BaseNPC_MakePhantomBlocker(self.0) } }
    /// VScript: `CDOTA_BaseNPC:MakeVisibleDueToAttack` (`server`)
    pub fn make_visible_due_to_attack(self, iTeam: i32, flRadius: f32) { unsafe { raw::dota_m_CDOTA_BaseNPC_MakeVisibleDueToAttack(self.0, iTeam, flRadius) } }
    /// VScript: `CDOTA_BaseNPC:MakeVisibleToTeam` (`server`)
    pub fn make_visible_to_team(self, iTeam: i32, flDuration: f32) { unsafe { raw::dota_m_CDOTA_BaseNPC_MakeVisibleToTeam(self.0, iTeam, flDuration) } }
    /// VScript: `CDOTA_BaseNPC:ManageModelChanges` (`server`)
    pub fn manage_model_changes(self) { unsafe { raw::dota_m_CDOTA_BaseNPC_ManageModelChanges(self.0) } }
    /// Sets the health to a specific value, with optional flags or inflictors.
    ///
    /// VScript: `CDOTA_BaseNPC:ModifyHealth` (`server`)
    pub fn modify_health(self, iDesiredHealthValue: i32, hAbility: Entity, bLethal: bool, iAdditionalFlags: i32) { unsafe { raw::dota_m_CDOTA_BaseNPC_ModifyHealth(self.0, iDesiredHealthValue, hAbility.0, if bLethal { 1 } else { 0 }, iAdditionalFlags) } }
    /// Move to follow a unit.
    ///
    /// VScript: `CDOTA_BaseNPC:MoveToNPC` (`server`)
    pub fn move_to_npc(self, hNPC: Entity) { unsafe { raw::dota_m_CDOTA_BaseNPC_MoveToNPC(self.0, hNPC.0) } }
    /// Give an item to another unit.
    ///
    /// VScript: `CDOTA_BaseNPC:MoveToNPCToGiveItem` (`server`)
    pub fn move_to_npc_to_give_item(self, hNPC: Entity, hItem: Entity) { unsafe { raw::dota_m_CDOTA_BaseNPC_MoveToNPCToGiveItem(self.0, hNPC.0, hItem.0) } }
    /// Issue a Move-To command.
    ///
    /// VScript: `CDOTA_BaseNPC:MoveToPosition` (`server`)
    pub fn move_to_position(self, vDest: Vec3) { unsafe { raw::dota_m_CDOTA_BaseNPC_MoveToPosition(self.0, vDest.x, vDest.y, vDest.z) } }
    /// Issue an Attack-Move-To command.
    ///
    /// VScript: `CDOTA_BaseNPC:MoveToPositionAggressive` (`server`)
    pub fn move_to_position_aggressive(self, vDest: Vec3) { unsafe { raw::dota_m_CDOTA_BaseNPC_MoveToPositionAggressive(self.0, vDest.x, vDest.y, vDest.z) } }
    /// Move to a target to attack.
    ///
    /// VScript: `CDOTA_BaseNPC:MoveToTargetToAttack` (`server`)
    pub fn move_to_target_to_attack(self, hTarget: Entity) { unsafe { raw::dota_m_CDOTA_BaseNPC_MoveToTargetToAttack(self.0, hTarget.0) } }
    /// VScript: `CDOTA_BaseNPC:NoHealthBar` (`both`)
    pub fn no_health_bar(self) -> bool { unsafe { raw::dota_m_CDOTA_BaseNPC_NoHealthBar(self.0) != 0 } }
    /// VScript: `CDOTA_BaseNPC:NoTeamMoveTo` (`both`)
    pub fn no_team_move_to(self) -> bool { unsafe { raw::dota_m_CDOTA_BaseNPC_NoTeamMoveTo(self.0) != 0 } }
    /// VScript: `CDOTA_BaseNPC:NoTeamSelect` (`both`)
    pub fn no_team_select(self) -> bool { unsafe { raw::dota_m_CDOTA_BaseNPC_NoTeamSelect(self.0) != 0 } }
    /// VScript: `CDOTA_BaseNPC:NoUnitCollision` (`both`)
    pub fn no_unit_collision(self) -> bool { unsafe { raw::dota_m_CDOTA_BaseNPC_NoUnitCollision(self.0) != 0 } }
    /// VScript: `CDOTA_BaseNPC:NotOnMinimap` (`both`)
    pub fn not_on_minimap(self) -> bool { unsafe { raw::dota_m_CDOTA_BaseNPC_NotOnMinimap(self.0) != 0 } }
    /// VScript: `CDOTA_BaseNPC:NotOnMinimapForEnemies` (`both`)
    pub fn not_on_minimap_for_enemies(self) -> bool { unsafe { raw::dota_m_CDOTA_BaseNPC_NotOnMinimapForEnemies(self.0) != 0 } }
    /// VScript: `CDOTA_BaseNPC:NotifyWearablesOfModelChange` (`server`)
    pub fn notify_wearables_of_model_change(self, bOriginalModel: bool) { unsafe { raw::dota_m_CDOTA_BaseNPC_NotifyWearablesOfModelChange(self.0, if bOriginalModel { 1 } else { 0 }) } }
    /// Tells the underlying AI to move in the given direction, skipping Dota orders.
    ///
    /// VScript: `CDOTA_BaseNPC:OnCommandMoveToDirection` (`server`)
    pub fn on_command_move_to_direction(self, vPos: Vec3) { unsafe { raw::dota_m_CDOTA_BaseNPC_OnCommandMoveToDirection(self.0, vPos.x, vPos.y, vPos.z) } }
    /// VScript: `CDOTA_BaseNPC:PassivesDisabled` (`both`)
    pub fn passives_disabled(self) -> bool { unsafe { raw::dota_m_CDOTA_BaseNPC_PassivesDisabled(self.0) != 0 } }
    /// Issue a Patrol-To command.
    ///
    /// VScript: `CDOTA_BaseNPC:PatrolToPosition` (`server`)
    pub fn patrol_to_position(self, vDest: Vec3) { unsafe { raw::dota_m_CDOTA_BaseNPC_PatrolToPosition(self.0, vDest.x, vDest.y, vDest.z) } }
    /// Performs an attack on a target.
    ///
    /// VScript: `CDOTA_BaseNPC:PerformAttack` (`server`)
    pub fn perform_attack(self, hTarget: Entity, bUseCastAttackOrb: bool, bProcessProcs: bool, bSkipCooldown: bool, bIgnoreInvis: bool, bUseProjectile: bool, bFakeAttack: bool, bNeverMiss: bool) -> f32 { unsafe { raw::dota_m_CDOTA_BaseNPC_PerformAttack(self.0, hTarget.0, if bUseCastAttackOrb { 1 } else { 0 }, if bProcessProcs { 1 } else { 0 }, if bSkipCooldown { 1 } else { 0 }, if bIgnoreInvis { 1 } else { 0 }, if bUseProjectile { 1 } else { 0 }, if bFakeAttack { 1 } else { 0 }, if bNeverMiss { 1 } else { 0 }) } }
    /// Pick up a dropped item.
    ///
    /// VScript: `CDOTA_BaseNPC:PickupDroppedItem` (`server`)
    pub fn pickup_dropped_item(self, hItem: Entity) { unsafe { raw::dota_m_CDOTA_BaseNPC_PickupDroppedItem(self.0, hItem.0) } }
    /// Pick up a rune.
    ///
    /// VScript: `CDOTA_BaseNPC:PickupRune` (`server`)
    pub fn pickup_rune(self, hItem: Entity) { unsafe { raw::dota_m_CDOTA_BaseNPC_PickupRune(self.0, hItem.0) } }
    /// Play a VCD on the NPC.
    ///
    /// VScript: `CDOTA_BaseNPC:PlayVCD` (`server`)
    pub fn play_vcd(self, pVCD: &str) { unsafe { raw::dota_m_CDOTA_BaseNPC_PlayVCD(self.0, pVCD.as_ptr(), pVCD.len()) } }
    /// VScript: `CDOTA_BaseNPC:ProvidesVision` (`both`)
    pub fn provides_vision(self) -> bool { unsafe { raw::dota_m_CDOTA_BaseNPC_ProvidesVision(self.0) != 0 } }
    /// VScript: `CDOTA_BaseNPC:Purge` (`server`)
    pub fn purge(self, bRemovePositiveBuffs: bool, bRemoveDebuffs: bool, bFrameOnly: bool, bRemoveStuns: bool, bRemoveExceptions: bool) { unsafe { raw::dota_m_CDOTA_BaseNPC_Purge(self.0, if bRemovePositiveBuffs { 1 } else { 0 }, if bRemoveDebuffs { 1 } else { 0 }, if bFrameOnly { 1 } else { 0 }, if bRemoveStuns { 1 } else { 0 }, if bRemoveExceptions { 1 } else { 0 }) } }
    /// Queue a response system concept with the TLK_DOTA_CUSTOM concept, after a delay.
    ///
    /// VScript: `CDOTA_BaseNPC:QueueConcept` (`server`)
    pub fn queue_concept(self, flDelay: f32, hCriteriaTable: Entity, hCompletionCallbackFn: Entity, hContext: Entity, hCallbackInfo: Entity) { unsafe { raw::dota_m_CDOTA_BaseNPC_QueueConcept(self.0, flDelay, hCriteriaTable.0, hCompletionCallbackFn.0, hContext.0, hCallbackInfo.0) } }
    /// Queue a response system concept with the TLK_DOTA_CUSTOM concept, after a delay, for the same team this speaker is on.
    ///
    /// VScript: `CDOTA_BaseNPC:QueueTeamConcept` (`server`)
    pub fn queue_team_concept(self, flDelay: f32, hCriteriaTable: Entity, hCompletionCallbackFn: Entity, hContext: Entity, hCallbackInfo: Entity) { unsafe { raw::dota_m_CDOTA_BaseNPC_QueueTeamConcept(self.0, flDelay, hCriteriaTable.0, hCompletionCallbackFn.0, hContext.0, hCallbackInfo.0) } }
    /// Queue a response system concept with the TLK_DOTA_CUSTOM concept, after a delay, for the same team this speaker is on. Is not played for spectators.
    ///
    /// VScript: `CDOTA_BaseNPC:QueueTeamConceptNoSpectators` (`server`)
    pub fn queue_team_concept_no_spectators(self, flDelay: f32, hCriteriaTable: Entity, hCompletionCallbackFn: Entity, hContext: Entity, hCallbackInfo: Entity) { unsafe { raw::dota_m_CDOTA_BaseNPC_QueueTeamConceptNoSpectators(self.0, flDelay, hCriteriaTable.0, hCompletionCallbackFn.0, hContext.0, hCallbackInfo.0) } }
    /// Remove an ability from this unit by name.
    ///
    /// VScript: `CDOTA_BaseNPC:RemoveAbility` (`server`)
    pub fn remove_ability(self, pszAbilityName: &str) { unsafe { raw::dota_m_CDOTA_BaseNPC_RemoveAbility(self.0, pszAbilityName.as_ptr(), pszAbilityName.len()) } }
    /// Remove the passed ability from this unit.
    ///
    /// VScript: `CDOTA_BaseNPC:RemoveAbilityByHandle` (`server`)
    pub fn remove_ability_by_handle(self, hAbility: Entity) { unsafe { raw::dota_m_CDOTA_BaseNPC_RemoveAbilityByHandle(self.0, hAbility.0) } }
    /// VScript: `CDOTA_BaseNPC:RemoveAbilityFromIndex`
    pub fn remove_ability_from_index(self, iIndex: i32) { unsafe { raw::dota_m_CDOTA_BaseNPC_RemoveAbilityFromIndex(self.0, iIndex) } }
    /// VScript: `CDOTA_BaseNPC:RemoveAbilityFromIndexByName` (`server`)
    pub fn remove_ability_from_index_by_name(self, pszAbilityName: &str) { unsafe { raw::dota_m_CDOTA_BaseNPC_RemoveAbilityFromIndexByName(self.0, pszAbilityName.as_ptr(), pszAbilityName.len()) } }
    /// VScript: `CDOTA_BaseNPC:RemoveAllModifiers` (`server`)
    pub fn remove_all_modifiers(self, targets: i32, bNow: bool, bPermanent: bool, bDeath: bool) { unsafe { raw::dota_m_CDOTA_BaseNPC_RemoveAllModifiers(self.0, targets, if bNow { 1 } else { 0 }, if bPermanent { 1 } else { 0 }, if bDeath { 1 } else { 0 }) } }
    /// Removes all copies of a modifier.
    ///
    /// VScript: `CDOTA_BaseNPC:RemoveAllModifiersOfName` (`server`)
    pub fn remove_all_modifiers_of_name(self, pszScriptName: &str) { unsafe { raw::dota_m_CDOTA_BaseNPC_RemoveAllModifiersOfName(self.0, pszScriptName.as_ptr(), pszScriptName.len()) } }
    /// Remove the given gesture activity.
    ///
    /// VScript: `CDOTA_BaseNPC:RemoveGesture` (`server`)
    pub fn remove_gesture(self, nActivity: i32) { unsafe { raw::dota_m_CDOTA_BaseNPC_RemoveGesture(self.0, nActivity) } }
    /// VScript: `CDOTA_BaseNPC:RemoveHorizontalMotionController` (`server`)
    pub fn remove_horizontal_motion_controller(self, hBuff: Entity) { unsafe { raw::dota_m_CDOTA_BaseNPC_RemoveHorizontalMotionController(self.0, hBuff.0) } }
    /// Removes the passed item from this unit's inventory and deletes it.
    ///
    /// VScript: `CDOTA_BaseNPC:RemoveItem` (`server`)
    pub fn remove_item(self, hItem: Entity) { unsafe { raw::dota_m_CDOTA_BaseNPC_RemoveItem(self.0, hItem.0) } }
    /// Removes a modifier.
    ///
    /// VScript: `CDOTA_BaseNPC:RemoveModifierByName` (`server`)
    pub fn remove_modifier_by_name(self, pszScriptName: &str) { unsafe { raw::dota_m_CDOTA_BaseNPC_RemoveModifierByName(self.0, pszScriptName.as_ptr(), pszScriptName.len()) } }
    /// Removes a modifier that was cast by the given caster.
    ///
    /// VScript: `CDOTA_BaseNPC:RemoveModifierByNameAndCaster` (`server`)
    pub fn remove_modifier_by_name_and_caster(self, pszScriptName: &str, hCaster: Entity) { unsafe { raw::dota_m_CDOTA_BaseNPC_RemoveModifierByNameAndCaster(self.0, pszScriptName.as_ptr(), pszScriptName.len(), hCaster.0) } }
    /// Remove the no draw flag.
    ///
    /// VScript: `CDOTA_BaseNPC:RemoveNoDraw` (`server`)
    pub fn remove_no_draw(self) { unsafe { raw::dota_m_CDOTA_BaseNPC_RemoveNoDraw(self.0) } }
    /// VScript: `CDOTA_BaseNPC:RemoveVerticalMotionController` (`server`)
    pub fn remove_vertical_motion_controller(self, hBuff: Entity) { unsafe { raw::dota_m_CDOTA_BaseNPC_RemoveVerticalMotionController(self.0, hBuff.0) } }
    /// VScript: `CDOTA_BaseNPC:ReserveAbilitySlot`
    pub fn reserve_ability_slot(self, iIndex: i32) { unsafe { raw::dota_m_CDOTA_BaseNPC_ReserveAbilitySlot(self.0, iIndex) } }
    /// Respawns the target unit if it can be respawned.
    ///
    /// VScript: `CDOTA_BaseNPC:RespawnUnit` (`server`)
    pub fn respawn_unit(self) { unsafe { raw::dota_m_CDOTA_BaseNPC_RespawnUnit(self.0) } }
    /// Gets this unit's attack range after all modifiers.
    ///
    /// VScript: `CDOTA_BaseNPC:Script_GetAttackRange` (`both`)
    pub fn script_get_attack_range(self) -> f32 { unsafe { raw::dota_m_CDOTA_BaseNPC_Script_GetAttackRange(self.0) } }
    /// Returns current magical armor value.
    ///
    /// VScript: `CDOTA_BaseNPC:Script_GetMagicalArmorValue` (`both`)
    pub fn script_get_magical_armor_value(self, inflictor: Entity) -> f32 { unsafe { raw::dota_m_CDOTA_BaseNPC_Script_GetMagicalArmorValue(self.0, inflictor.0) } }
    /// VScript: `CDOTA_BaseNPC:Script_IsDeniable` (`both`)
    pub fn script_is_deniable(self) -> bool { unsafe { raw::dota_m_CDOTA_BaseNPC_Script_IsDeniable(self.0) != 0 } }
    /// Remove mana from this unit, this can be used for involuntary mana loss, not for mana that is spent.
    ///
    /// VScript: `CDOTA_BaseNPC:Script_ReduceMana` (`server`)
    pub fn script_reduce_mana(self, flMana: f32, hAbility: Entity) -> f32 { unsafe { raw::dota_m_CDOTA_BaseNPC_Script_ReduceMana(self.0, flMana, hAbility.0) } }
    /// Sells the passed item in this unit's inventory.
    ///
    /// VScript: `CDOTA_BaseNPC:SellItem` (`server`)
    pub fn sell_item(self, hItem: Entity) { unsafe { raw::dota_m_CDOTA_BaseNPC_SellItem(self.0, hItem.0) } }
    /// Set the ability by index.
    ///
    /// VScript: `CDOTA_BaseNPC:SetAbilityByIndex` (`server`)
    pub fn set_ability_by_index(self, hAbility: Entity, iIndex: i32) { unsafe { raw::dota_m_CDOTA_BaseNPC_SetAbilityByIndex(self.0, hAbility.0, iIndex) } }
    /// VScript: `CDOTA_BaseNPC:SetAcquisitionRange` (`server`)
    pub fn set_acquisition_range(self, nRange: i32) { unsafe { raw::dota_m_CDOTA_BaseNPC_SetAcquisitionRange(self.0, nRange) } }
    /// Combat involving this creature will have this weight added to the music calcuations.
    ///
    /// VScript: `CDOTA_BaseNPC:SetAdditionalBattleMusicWeight` (`server`)
    pub fn set_additional_battle_music_weight(self, flWeight: f32) { unsafe { raw::dota_m_CDOTA_BaseNPC_SetAdditionalBattleMusicWeight(self.0, flWeight) } }
    /// Set this unit's aggro target to a specified unit.
    ///
    /// VScript: `CDOTA_BaseNPC:SetAggroTarget` (`server`)
    pub fn set_aggro_target(self, hAggroTarget: Entity) { unsafe { raw::dota_m_CDOTA_BaseNPC_SetAggroTarget(self.0, hAggroTarget.0) } }
    /// VScript: `CDOTA_BaseNPC:SetAttackCapability` (`server`)
    pub fn set_attack_capability(self, iAttackCapabilities: i32) { unsafe { raw::dota_m_CDOTA_BaseNPC_SetAttackCapability(self.0, iAttackCapabilities) } }
    /// VScript: `CDOTA_BaseNPC:SetAttacking` (`server`)
    pub fn set_attacking(self, hAttackTarget: Entity) { unsafe { raw::dota_m_CDOTA_BaseNPC_SetAttacking(self.0, hAttackTarget.0) } }
    /// VScript: `CDOTA_BaseNPC:SetBaseAttackTime` (`server`)
    pub fn set_base_attack_time(self, flBaseAttackTime: f32) { unsafe { raw::dota_m_CDOTA_BaseNPC_SetBaseAttackTime(self.0, flBaseAttackTime) } }
    /// Sets the maximum base damage.
    ///
    /// VScript: `CDOTA_BaseNPC:SetBaseDamageMax` (`server`)
    pub fn set_base_damage_max(self, nMax: i32) { unsafe { raw::dota_m_CDOTA_BaseNPC_SetBaseDamageMax(self.0, nMax) } }
    /// Sets the minimum base damage.
    ///
    /// VScript: `CDOTA_BaseNPC:SetBaseDamageMin` (`server`)
    pub fn set_base_damage_min(self, nMin: i32) { unsafe { raw::dota_m_CDOTA_BaseNPC_SetBaseDamageMin(self.0, nMin) } }
    /// VScript: `CDOTA_BaseNPC:SetBaseHealthRegen` (`server`)
    pub fn set_base_health_regen(self, flHealthRegen: f32) { unsafe { raw::dota_m_CDOTA_BaseNPC_SetBaseHealthRegen(self.0, flHealthRegen) } }
    /// Sets base magical armor value.
    ///
    /// VScript: `CDOTA_BaseNPC:SetBaseMagicalResistanceValue` (`server`)
    pub fn set_base_magical_resistance_value(self, flMagicalResistanceValue: f32) { unsafe { raw::dota_m_CDOTA_BaseNPC_SetBaseMagicalResistanceValue(self.0, flMagicalResistanceValue) } }
    /// VScript: `CDOTA_BaseNPC:SetBaseManaRegen` (`server`)
    pub fn set_base_mana_regen(self, flManaRegen: f32) { unsafe { raw::dota_m_CDOTA_BaseNPC_SetBaseManaRegen(self.0, flManaRegen) } }
    /// Set a new base max health value.
    ///
    /// VScript: `CDOTA_BaseNPC:SetBaseMaxHealth` (`server`)
    pub fn set_base_max_health(self, flBaseMaxHealth: f32) { unsafe { raw::dota_m_CDOTA_BaseNPC_SetBaseMaxHealth(self.0, flBaseMaxHealth) } }
    /// VScript: `CDOTA_BaseNPC:SetBaseMoveSpeed` (`server`)
    pub fn set_base_move_speed(self, iMoveSpeed: i32) { unsafe { raw::dota_m_CDOTA_BaseNPC_SetBaseMoveSpeed(self.0, iMoveSpeed) } }
    /// Set whether or not this unit is allowed to sell items (bCanSellItems).
    ///
    /// VScript: `CDOTA_BaseNPC:SetCanSellItems` (`server`)
    pub fn set_can_sell_items(self, bCanSell: bool) { unsafe { raw::dota_m_CDOTA_BaseNPC_SetCanSellItems(self.0, if bCanSell { 1 } else { 0 }) } }
    /// Set this unit controllable by all players.
    ///
    /// VScript: `CDOTA_BaseNPC:SetControllableByAllPlayers` (`server`)
    pub fn set_controllable_by_all_players(self, bControllableByAllPlayers: bool) { unsafe { raw::dota_m_CDOTA_BaseNPC_SetControllableByAllPlayers(self.0, if bControllableByAllPlayers { 1 } else { 0 }) } }
    /// Set this unit controllable by the player with the passed ID.
    ///
    /// VScript: `CDOTA_BaseNPC:SetControllableByPlayer` (`server`)
    pub fn set_controllable_by_player(self, nPlayerID: i32, bSkipAdjustingPosition: bool) { unsafe { raw::dota_m_CDOTA_BaseNPC_SetControllableByPlayer(self.0, nPlayerID, if bSkipAdjustingPosition { 1 } else { 0 }) } }
    /// VScript: `CDOTA_BaseNPC:SetCursorCastTarget` (`server`)
    pub fn set_cursor_cast_target(self, hEntity: Entity) { unsafe { raw::dota_m_CDOTA_BaseNPC_SetCursorCastTarget(self.0, hEntity.0) } }
    /// VScript: `CDOTA_BaseNPC:SetCursorPosition` (`server`)
    pub fn set_cursor_position(self, vLocation: Vec3) { unsafe { raw::dota_m_CDOTA_BaseNPC_SetCursorPosition(self.0, vLocation.x, vLocation.y, vLocation.z) } }
    /// VScript: `CDOTA_BaseNPC:SetCursorTargetingNothing` (`server`)
    pub fn set_cursor_targeting_nothing(self, bTargetingNothing: bool) { unsafe { raw::dota_m_CDOTA_BaseNPC_SetCursorTargetingNothing(self.0, if bTargetingNothing { 1 } else { 0 }) } }
    /// VScript: `CDOTA_BaseNPC:SetCustomHealthLabel` (`server`)
    pub fn set_custom_health_label(self, pLabel: &str, r: i32, g: i32, b: i32) { unsafe { raw::dota_m_CDOTA_BaseNPC_SetCustomHealthLabel(self.0, pLabel.as_ptr(), pLabel.len(), r, g, b) } }
    /// Set the base vision range.
    ///
    /// VScript: `CDOTA_BaseNPC:SetDayTimeVisionRange` (`server`)
    pub fn set_day_time_vision_range(self, iRange: i32) { unsafe { raw::dota_m_CDOTA_BaseNPC_SetDayTimeVisionRange(self.0, iRange) } }
    /// Set the XP bounty on this unit.
    ///
    /// VScript: `CDOTA_BaseNPC:SetDeathXP` (`server`)
    pub fn set_death_xp(self, iXPBounty: i32) { unsafe { raw::dota_m_CDOTA_BaseNPC_SetDeathXP(self.0, iXPBounty) } }
    /// VScript: `CDOTA_BaseNPC:SetFollowRange` (`server`)
    pub fn set_follow_range(self, flFollowRange: f32) { unsafe { raw::dota_m_CDOTA_BaseNPC_SetFollowRange(self.0, flFollowRange) } }
    /// VScript: `CDOTA_BaseNPC:SetForceAttackTarget` (`server`)
    pub fn set_force_attack_target(self, hNPC: Entity) { unsafe { raw::dota_m_CDOTA_BaseNPC_SetForceAttackTarget(self.0, hNPC.0) } }
    /// VScript: `CDOTA_BaseNPC:SetForceAttackTargetAlly` (`server`)
    pub fn set_force_attack_target_ally(self, hNPC: Entity) { unsafe { raw::dota_m_CDOTA_BaseNPC_SetForceAttackTargetAlly(self.0, hNPC.0) } }
    /// Set if this unit has an inventory.
    ///
    /// VScript: `CDOTA_BaseNPC:SetHasInventory` (`server`)
    pub fn set_has_inventory(self, bHasInventory: bool) { unsafe { raw::dota_m_CDOTA_BaseNPC_SetHasInventory(self.0, if bHasInventory { 1 } else { 0 }) } }
    /// VScript: `CDOTA_BaseNPC:SetHealthBarOffsetOverride` (`server`)
    pub fn set_health_bar_offset_override(self, nOffset: i32) { unsafe { raw::dota_m_CDOTA_BaseNPC_SetHealthBarOffsetOverride(self.0, nOffset) } }
    /// Set the collision hull radius of this NPC.
    ///
    /// VScript: `CDOTA_BaseNPC:SetHullRadius` (`server`)
    pub fn set_hull_radius(self, flHullRadius: f32) { unsafe { raw::dota_m_CDOTA_BaseNPC_SetHullRadius(self.0, flHullRadius) } }
    /// VScript: `CDOTA_BaseNPC:SetIdleAcquire` (`server`)
    pub fn set_idle_acquire(self, bIdleAcquire: bool) { unsafe { raw::dota_m_CDOTA_BaseNPC_SetIdleAcquire(self.0, if bIdleAcquire { 1 } else { 0 }) } }
    /// Sets the initial waypoint goal for this NPC.
    ///
    /// VScript: `CDOTA_BaseNPC:SetInitialGoalEntity` (`server`)
    pub fn set_initial_goal_entity(self, hGoal: Entity) { unsafe { raw::dota_m_CDOTA_BaseNPC_SetInitialGoalEntity(self.0, hGoal.0) } }
    /// Set waypoint position for this NPC.
    ///
    /// VScript: `CDOTA_BaseNPC:SetInitialGoalPosition` (`server`)
    pub fn set_initial_goal_position(self, vPosition: Vec3) { unsafe { raw::dota_m_CDOTA_BaseNPC_SetInitialGoalPosition(self.0, vPosition.x, vPosition.y, vPosition.z) } }
    /// Set the mana on this unit.
    ///
    /// VScript: `CDOTA_BaseNPC:SetMana` (`server`)
    pub fn set_mana(self, flMana: f32) { unsafe { raw::dota_m_CDOTA_BaseNPC_SetMana(self.0, flMana) } }
    /// Set the maximum mana of this unit.
    ///
    /// VScript: `CDOTA_BaseNPC:SetMaxMana` (`server`)
    pub fn set_max_mana(self, flMaxMana: f32) { unsafe { raw::dota_m_CDOTA_BaseNPC_SetMaxMana(self.0, flMaxMana) } }
    /// Set the maximum gold bounty for this unit.
    ///
    /// VScript: `CDOTA_BaseNPC:SetMaximumGoldBounty` (`server`)
    pub fn set_maximum_gold_bounty(self, iGoldBountyMax: i32) { unsafe { raw::dota_m_CDOTA_BaseNPC_SetMaximumGoldBounty(self.0, iGoldBountyMax) } }
    /// Set the minimum gold bounty for this unit.
    ///
    /// VScript: `CDOTA_BaseNPC:SetMinimumGoldBounty` (`server`)
    pub fn set_minimum_gold_bounty(self, iGoldBountyMin: i32) { unsafe { raw::dota_m_CDOTA_BaseNPC_SetMinimumGoldBounty(self.0, iGoldBountyMin) } }
    /// Sets the stack count of a given modifier.
    ///
    /// VScript: `CDOTA_BaseNPC:SetModifierStackCount` (`server`)
    pub fn set_modifier_stack_count(self, pszScriptName: &str, hCaster: Entity, nStackCount: i32) { unsafe { raw::dota_m_CDOTA_BaseNPC_SetModifierStackCount(self.0, pszScriptName.as_ptr(), pszScriptName.len(), hCaster.0, nStackCount) } }
    /// VScript: `CDOTA_BaseNPC:SetMoveCapability` (`server`)
    pub fn set_move_capability(self, iMoveCapabilities: i32) { unsafe { raw::dota_m_CDOTA_BaseNPC_SetMoveCapability(self.0, iMoveCapabilities) } }
    /// Set whether this NPC is required to reach each goal entity, rather than being allowed to unkink their path.
    ///
    /// VScript: `CDOTA_BaseNPC:SetMustReachEachGoalEntity` (`server`)
    pub fn set_must_reach_each_goal_entity(self, must: bool) { unsafe { raw::dota_m_CDOTA_BaseNPC_SetMustReachEachGoalEntity(self.0, if must { 1 } else { 0 }) } }
    /// If set to true, we will never attempt to move this unit to clear space, even when it unphases.
    ///
    /// VScript: `CDOTA_BaseNPC:SetNeverMoveToClearSpace` (`server`)
    pub fn set_never_move_to_clear_space(self, neverMoveToClearSpace: bool) { unsafe { raw::dota_m_CDOTA_BaseNPC_SetNeverMoveToClearSpace(self.0, if neverMoveToClearSpace { 1 } else { 0 }) } }
    /// Returns the vision range after modifiers.
    ///
    /// VScript: `CDOTA_BaseNPC:SetNightTimeVisionRange` (`server`)
    pub fn set_night_time_vision_range(self, iRange: i32) { unsafe { raw::dota_m_CDOTA_BaseNPC_SetNightTimeVisionRange(self.0, iRange) } }
    /// Sets the original model of this entity, which it will tend to fall back to anytime its state changes.
    ///
    /// VScript: `CDOTA_BaseNPC:SetOriginalModel` (`server`)
    pub fn set_original_model(self, pszModelName: &str) { unsafe { raw::dota_m_CDOTA_BaseNPC_SetOriginalModel(self.0, pszModelName.as_ptr(), pszModelName.len()) } }
    /// Sets base physical armor value.
    ///
    /// VScript: `CDOTA_BaseNPC:SetPhysicalArmorBaseValue` (`server`)
    pub fn set_physical_armor_base_value(self, flPhysicalArmorValue: f32) { unsafe { raw::dota_m_CDOTA_BaseNPC_SetPhysicalArmorBaseValue(self.0, flPhysicalArmorValue) } }
    /// VScript: `CDOTA_BaseNPC:SetRangedProjectileName` (`server`)
    pub fn set_ranged_projectile_name(self, pProjectileName: &str) { unsafe { raw::dota_m_CDOTA_BaseNPC_SetRangedProjectileName(self.0, pProjectileName.as_ptr(), pProjectileName.len()) } }
    /// Sets the client side map reveal radius for this unit.
    ///
    /// VScript: `CDOTA_BaseNPC:SetRevealRadius` (`server`)
    pub fn set_reveal_radius(self, revealRadius: f32) { unsafe { raw::dota_m_CDOTA_BaseNPC_SetRevealRadius(self.0, revealRadius) } }
    /// VScript: `CDOTA_BaseNPC:SetShouldComputeRemainingPathLength` (`server`)
    pub fn set_should_compute_remaining_path_length(self, bCompute: bool) { unsafe { raw::dota_m_CDOTA_BaseNPC_SetShouldComputeRemainingPathLength(self.0, if bCompute { 1 } else { 0 }) } }
    /// VScript: `CDOTA_BaseNPC:SetShouldDoFlyHeightVisual` (`server`)
    pub fn set_should_do_fly_height_visual(self, bShouldVisuallyFly: bool) { unsafe { raw::dota_m_CDOTA_BaseNPC_SetShouldDoFlyHeightVisual(self.0, if bShouldVisuallyFly { 1 } else { 0 }) } }
    /// VScript: `CDOTA_BaseNPC:SetStolenScepter` (`server`)
    pub fn set_stolen_scepter(self, bStolenScepter: bool) { unsafe { raw::dota_m_CDOTA_BaseNPC_SetStolenScepter(self.0, if bStolenScepter { 1 } else { 0 }) } }
    /// VScript: `CDOTA_BaseNPC:SetUnitCanRespawn` (`server`)
    pub fn set_unit_can_respawn(self, bCanRespawn: bool) { unsafe { raw::dota_m_CDOTA_BaseNPC_SetUnitCanRespawn(self.0, if bCanRespawn { 1 } else { 0 }) } }
    /// VScript: `CDOTA_BaseNPC:SetUnitName` (`server`)
    pub fn set_unit_name(self, pName: &str) { unsafe { raw::dota_m_CDOTA_BaseNPC_SetUnitName(self.0, pName.as_ptr(), pName.len()) } }
    /// VScript: `CDOTA_BaseNPC:ShouldIdleAcquire` (`server`)
    pub fn should_idle_acquire(self) -> bool { unsafe { raw::dota_m_CDOTA_BaseNPC_ShouldIdleAcquire(self.0) != 0 } }
    /// Speak a response system concept with the TLK_DOTA_CUSTOM concept.
    ///
    /// VScript: `CDOTA_BaseNPC:SpeakConcept` (`server`)
    pub fn speak_concept(self, hCriteriaTable: Entity) { unsafe { raw::dota_m_CDOTA_BaseNPC_SpeakConcept(self.0, hCriteriaTable.0) } }
    /// Spend mana from this unit, this can be used for spending mana from abilities or item usage.
    ///
    /// VScript: `CDOTA_BaseNPC:SpendMana` (`server`)
    pub fn spend_mana(self, flManaSpent: f32, hAbility: Entity) { unsafe { raw::dota_m_CDOTA_BaseNPC_SpendMana(self.0, flManaSpent, hAbility.0) } }
    /// Add the given gesture activity.
    ///
    /// VScript: `CDOTA_BaseNPC:StartGesture` (`server`)
    pub fn start_gesture(self, nActivity: i32) { unsafe { raw::dota_m_CDOTA_BaseNPC_StartGesture(self.0, nActivity) } }
    /// Add the given gesture activity faded according to its sequence settings.
    ///
    /// VScript: `CDOTA_BaseNPC:StartGestureFadeWithSequenceSettings` (`server`)
    pub fn start_gesture_fade_with_sequence_settings(self, nActivity: i32) { unsafe { raw::dota_m_CDOTA_BaseNPC_StartGestureFadeWithSequenceSettings(self.0, nActivity) } }
    /// Add the given gesture activity faded according to to the parameters.
    ///
    /// VScript: `CDOTA_BaseNPC:StartGestureWithFade` (`server`)
    pub fn start_gesture_with_fade(self, nActivity: i32, fFadeIn: f32, fFadeOut: f32) { unsafe { raw::dota_m_CDOTA_BaseNPC_StartGestureWithFade(self.0, nActivity, fFadeIn, fFadeOut) } }
    /// Add the given gesture activity faded according to to the parameters and with a playback rate override.
    ///
    /// VScript: `CDOTA_BaseNPC:StartGestureWithFadeAndPlaybackRate` (`server`)
    pub fn start_gesture_with_fade_and_playback_rate(self, nActivity: i32, fFadeIn: f32, fFadeOut: f32, flRate: f32) { unsafe { raw::dota_m_CDOTA_BaseNPC_StartGestureWithFadeAndPlaybackRate(self.0, nActivity, fFadeIn, fFadeOut, flRate) } }
    /// Add the given gesture activity with a playback rate override.
    ///
    /// VScript: `CDOTA_BaseNPC:StartGestureWithPlaybackRate` (`server`)
    pub fn start_gesture_with_playback_rate(self, nActivity: i32, flRate: f32) { unsafe { raw::dota_m_CDOTA_BaseNPC_StartGestureWithPlaybackRate(self.0, nActivity, flRate) } }
    /// Stop the current order.
    ///
    /// VScript: `CDOTA_BaseNPC:Stop` (`server`)
    pub fn stop(self) { unsafe { raw::dota_m_CDOTA_BaseNPC_Stop(self.0) } }
    /// VScript: `CDOTA_BaseNPC:StopFacing` (`server`)
    pub fn stop_facing(self) { unsafe { raw::dota_m_CDOTA_BaseNPC_StopFacing(self.0) } }
    /// Swaps the slots of the two passed abilities and sets them enabled/disabled.
    ///
    /// VScript: `CDOTA_BaseNPC:SwapAbilities` (`server`)
    pub fn swap_abilities(self, pAbilityName1: &str, pAbilityName2: &str, bEnable1: bool, bEnable2: bool) { unsafe { raw::dota_m_CDOTA_BaseNPC_SwapAbilities(self.0, pAbilityName1.as_ptr(), pAbilityName1.len(), pAbilityName2.as_ptr(), pAbilityName2.len(), if bEnable1 { 1 } else { 0 }, if bEnable2 { 1 } else { 0 }) } }
    /// Swap the contents of two item slots (slot1, slot2).
    ///
    /// VScript: `CDOTA_BaseNPC:SwapItems` (`server`)
    pub fn swap_items(self, nSlot1: i32, nSlot2: i32) { unsafe { raw::dota_m_CDOTA_BaseNPC_SwapItems(self.0, nSlot1, nSlot2) } }
    /// Removed the passed item from this unit's inventory. Returns the passed item.
    ///
    /// VScript: `CDOTA_BaseNPC:TakeItem` (`server`)
    pub fn take_item(self, hItem: Entity) -> Entity { Entity(unsafe { raw::dota_m_CDOTA_BaseNPC_TakeItem(self.0, hItem.0) }) }
    /// VScript: `CDOTA_BaseNPC:TimeUntilNextAttack` (`server`)
    pub fn time_until_next_attack(self) -> f32 { unsafe { raw::dota_m_CDOTA_BaseNPC_TimeUntilNextAttack(self.0) } }
    /// VScript: `CDOTA_BaseNPC:TriggerModifierDodge` (`server`)
    pub fn trigger_modifier_dodge(self, hAbility: Entity, hBuff: Entity) -> bool { unsafe { raw::dota_m_CDOTA_BaseNPC_TriggerModifierDodge(self.0, hAbility.0, hBuff.0) != 0 } }
    /// VScript: `CDOTA_BaseNPC:TriggerSpellAbsorb` (`server`)
    pub fn trigger_spell_absorb(self, hAbility: Entity) -> bool { unsafe { raw::dota_m_CDOTA_BaseNPC_TriggerSpellAbsorb(self.0, hAbility.0) != 0 } }
    /// Trigger the Lotus Orb-like effect.(hAbility).
    ///
    /// VScript: `CDOTA_BaseNPC:TriggerSpellReflect` (`server`)
    pub fn trigger_spell_reflect(self, hAbility: Entity) { unsafe { raw::dota_m_CDOTA_BaseNPC_TriggerSpellReflect(self.0, hAbility.0) } }
    /// Makes the first ability unhidden, and puts it where second ability currently is. Will do nothing if the first ability is already unhidden and in a valid slot.
    ///
    /// VScript: `CDOTA_BaseNPC:UnHideAbilityToSlot` (`server`)
    pub fn un_hide_ability_to_slot(self, pszAbilityName: &str, pszReplacedAbilityName: &str) { unsafe { raw::dota_m_CDOTA_BaseNPC_UnHideAbilityToSlot(self.0, pszAbilityName.as_ptr(), pszAbilityName.len(), pszReplacedAbilityName.as_ptr(), pszReplacedAbilityName.len()) } }
    /// Can the unit respawn?
    ///
    /// VScript: `CDOTA_BaseNPC:UnitCanRespawn` (`both`)
    pub fn unit_can_respawn(self) -> bool { unsafe { raw::dota_m_CDOTA_BaseNPC_UnitCanRespawn(self.0) != 0 } }
    /// VScript: `CDOTA_BaseNPC:WasKilledPassively` (`server`)
    pub fn was_killed_passively(self) -> bool { unsafe { raw::dota_m_CDOTA_BaseNPC_WasKilledPassively(self.0) != 0 } }
    /// Get the invulnerability count for a building.
    ///
    /// VScript: `CDOTA_BaseNPC_Building:GetInvulnCount` (`server`)
    pub fn get_invuln_count(self) -> i32 { unsafe { raw::dota_m_CDOTA_BaseNPC_Building_GetInvulnCount(self.0) } }
    /// Set the invulnerability counter of this building.
    ///
    /// VScript: `CDOTA_BaseNPC_Building:SetInvulnCount` (`server`)
    pub fn set_invuln_count(self, nInvulnCount: i32) { unsafe { raw::dota_m_CDOTA_BaseNPC_Building_SetInvulnCount(self.0, nInvulnCount) } }
    /// Add the specified item drop to this creature.
    ///
    /// VScript: `CDOTA_BaseNPC_Creature:AddItemDrop` (`server`)
    pub fn add_item_drop(self, hDropData: Entity) { unsafe { raw::dota_m_CDOTA_BaseNPC_Creature_AddItemDrop(self.0, hDropData.0) } }
    /// Level the creature up by the specified number of levels.
    ///
    /// VScript: `CDOTA_BaseNPC_Creature:CreatureLevelUp` (`server`)
    pub fn creature_level_up(self, iLevels: i32) { unsafe { raw::dota_m_CDOTA_BaseNPC_Creature_CreatureLevelUp(self.0, iLevels) } }
    /// Set creature's current disable resistance.
    ///
    /// VScript: `CDOTA_BaseNPC_Creature:GetDisableResistance` (`server`)
    pub fn get_disable_resistance(self) -> f32 { unsafe { raw::dota_m_CDOTA_BaseNPC_Creature_GetDisableResistance(self.0) } }
    /// Set creature's current disable resistance from ultimates.
    ///
    /// VScript: `CDOTA_BaseNPC_Creature:GetUltimateDisableResistance` (`server`)
    pub fn get_ultimate_disable_resistance(self) -> f32 { unsafe { raw::dota_m_CDOTA_BaseNPC_Creature_GetUltimateDisableResistance(self.0) } }
    /// Is this unit a champion?
    ///
    /// VScript: `CDOTA_BaseNPC_Creature:IsChampion` (`server`)
    pub fn is_champion(self) -> bool { unsafe { raw::dota_m_CDOTA_BaseNPC_Creature_IsChampion(self.0) != 0 } }
    /// Remove all item drops from this creature.
    ///
    /// VScript: `CDOTA_BaseNPC_Creature:RemoveAllItemDrops` (`server`)
    pub fn remove_all_item_drops(self) { unsafe { raw::dota_m_CDOTA_BaseNPC_Creature_RemoveAllItemDrops(self.0) } }
    /// Does this creature aggro on the owner of the attacking unit when taking damage?
    ///
    /// VScript: `CDOTA_BaseNPC_Creature:SetAggroOnOwnerOnDamage` (`server`)
    pub fn set_aggro_on_owner_on_damage(self, bAggro: bool) { unsafe { raw::dota_m_CDOTA_BaseNPC_Creature_SetAggroOnOwnerOnDamage(self.0, if bAggro { 1 } else { 0 }) } }
    /// Set the armor gained per level on this creature.
    ///
    /// VScript: `CDOTA_BaseNPC_Creature:SetArmorGain` (`server`)
    pub fn set_armor_gain(self, flArmorGain: f32) { unsafe { raw::dota_m_CDOTA_BaseNPC_Creature_SetArmorGain(self.0, flArmorGain) } }
    /// Set the attack time gained per level on this creature.
    ///
    /// VScript: `CDOTA_BaseNPC_Creature:SetAttackTimeGain` (`server`)
    pub fn set_attack_time_gain(self, flAttackTimeGain: f32) { unsafe { raw::dota_m_CDOTA_BaseNPC_Creature_SetAttackTimeGain(self.0, flAttackTimeGain) } }
    /// Set the bounty gold gained per level on this creature.
    ///
    /// VScript: `CDOTA_BaseNPC_Creature:SetBountyGain` (`server`)
    pub fn set_bounty_gain(self, nBountyGain: i32) { unsafe { raw::dota_m_CDOTA_BaseNPC_Creature_SetBountyGain(self.0, nBountyGain) } }
    /// Flag this unit as a champion creature.
    ///
    /// VScript: `CDOTA_BaseNPC_Creature:SetChampion` (`server`)
    pub fn set_champion(self, bIsChampion: bool) { unsafe { raw::dota_m_CDOTA_BaseNPC_Creature_SetChampion(self.0, if bIsChampion { 1 } else { 0 }) } }
    /// Set the damage gained per level on this creature.
    ///
    /// VScript: `CDOTA_BaseNPC_Creature:SetDamageGain` (`server`)
    pub fn set_damage_gain(self, nDamageGain: i32) { unsafe { raw::dota_m_CDOTA_BaseNPC_Creature_SetDamageGain(self.0, nDamageGain) } }
    /// Set creature's current disable resistance.
    ///
    /// VScript: `CDOTA_BaseNPC_Creature:SetDisableResistance` (`server`)
    pub fn set_disable_resistance(self, flDisableResistance: f32) { unsafe { raw::dota_m_CDOTA_BaseNPC_Creature_SetDisableResistance(self.0, flDisableResistance) } }
    /// Set the disable resistance gained per level on this creature.
    ///
    /// VScript: `CDOTA_BaseNPC_Creature:SetDisableResistanceGain` (`server`)
    pub fn set_disable_resistance_gain(self, flDisableResistanceGain: f32) { unsafe { raw::dota_m_CDOTA_BaseNPC_Creature_SetDisableResistanceGain(self.0, flDisableResistanceGain) } }
    /// Switches visible econ item group.
    ///
    /// VScript: `CDOTA_BaseNPC_Creature:SetEconItemGroup` (`server`)
    pub fn set_econ_item_group(self, nGroup: i32) { unsafe { raw::dota_m_CDOTA_BaseNPC_Creature_SetEconItemGroup(self.0, nGroup) } }
    /// Set the hit points gained per level on this creature.
    ///
    /// VScript: `CDOTA_BaseNPC_Creature:SetHPGain` (`server`)
    pub fn set_hp_gain(self, nHPGain: i32) { unsafe { raw::dota_m_CDOTA_BaseNPC_Creature_SetHPGain(self.0, nHPGain) } }
    /// Set the hit points regen gained per level on this creature.
    ///
    /// VScript: `CDOTA_BaseNPC_Creature:SetHPRegenGain` (`server`)
    pub fn set_hp_regen_gain(self, flHPRegenGain: f32) { unsafe { raw::dota_m_CDOTA_BaseNPC_Creature_SetHPRegenGain(self.0, flHPRegenGain) } }
    /// Set the magic resistance gained per level on this creature.
    ///
    /// VScript: `CDOTA_BaseNPC_Creature:SetMagicResistanceGain` (`server`)
    pub fn set_magic_resistance_gain(self, flMagicResistanceGain: f32) { unsafe { raw::dota_m_CDOTA_BaseNPC_Creature_SetMagicResistanceGain(self.0, flMagicResistanceGain) } }
    /// Set the mana points gained per level on this creature.
    ///
    /// VScript: `CDOTA_BaseNPC_Creature:SetManaGain` (`server`)
    pub fn set_mana_gain(self, nManaGain: i32) { unsafe { raw::dota_m_CDOTA_BaseNPC_Creature_SetManaGain(self.0, nManaGain) } }
    /// Set the mana points regen gained per level on this creature.
    ///
    /// VScript: `CDOTA_BaseNPC_Creature:SetManaRegenGain` (`server`)
    pub fn set_mana_regen_gain(self, flManaRegenGain: f32) { unsafe { raw::dota_m_CDOTA_BaseNPC_Creature_SetManaRegenGain(self.0, flManaRegenGain) } }
    /// Set the move speed gained per level on this creature.
    ///
    /// VScript: `CDOTA_BaseNPC_Creature:SetMoveSpeedGain` (`server`)
    pub fn set_move_speed_gain(self, nMoveSpeedGain: i32) { unsafe { raw::dota_m_CDOTA_BaseNPC_Creature_SetMoveSpeedGain(self.0, nMoveSpeedGain) } }
    /// Set whether creatures require reaching their end path before becoming idle.
    ///
    /// VScript: `CDOTA_BaseNPC_Creature:SetRequiresReachingEndPath` (`server`)
    pub fn set_requires_reaching_end_path(self, bRequiresReachingEndPath: bool) { unsafe { raw::dota_m_CDOTA_BaseNPC_Creature_SetRequiresReachingEndPath(self.0, if bRequiresReachingEndPath { 1 } else { 0 }) } }
    /// Set creature's current disable resistance from ultimates.
    ///
    /// VScript: `CDOTA_BaseNPC_Creature:SetUltimateDisableResistance` (`server`)
    pub fn set_ultimate_disable_resistance(self, flUltDisableResistance: f32) { unsafe { raw::dota_m_CDOTA_BaseNPC_Creature_SetUltimateDisableResistance(self.0, flUltDisableResistance) } }
    /// Set the XP gained per level on this creature.
    ///
    /// VScript: `CDOTA_BaseNPC_Creature:SetXPGain` (`server`)
    pub fn set_xp_gain(self, nXPGain: i32) { unsafe { raw::dota_m_CDOTA_BaseNPC_Creature_SetXPGain(self.0, nXPGain) } }
    /// VScript: `CDOTA_BaseNPC_Hero:AddExperience` (`server`)
    pub fn add_experience(self, flXP: f32, nReason: i32, bApplyBotDifficultyScaling: bool, bIncrementTotal: bool, nCloneCount: i32) -> bool { unsafe { raw::dota_m_CDOTA_BaseNPC_Hero_AddExperience(self.0, flXP, nReason, if bApplyBotDifficultyScaling { 1 } else { 0 }, if bIncrementTotal { 1 } else { 0 }, nCloneCount) != 0 } }
    /// Spend the gold and buyback with this hero.
    ///
    /// VScript: `CDOTA_BaseNPC_Hero:Buyback` (`server`)
    pub fn buyback(self) { unsafe { raw::dota_m_CDOTA_BaseNPC_Hero_Buyback(self.0) } }
    /// Recalculate all stats after the hero gains stats.
    ///
    /// VScript: `CDOTA_BaseNPC_Hero:CalculateStatBonus` (`server`)
    pub fn calculate_stat_bonus(self, bForce: bool) { unsafe { raw::dota_m_CDOTA_BaseNPC_Hero_CalculateStatBonus(self.0, if bForce { 1 } else { 0 }) } }
    /// Returns boolean value result of buyback gold limit time less than game time.
    ///
    /// VScript: `CDOTA_BaseNPC_Hero:CanEarnGold` (`server`)
    pub fn can_earn_gold(self) -> bool { unsafe { raw::dota_m_CDOTA_BaseNPC_Hero_CanEarnGold(self.0) != 0 } }
    /// Value is stored in PlayerResource.
    ///
    /// VScript: `CDOTA_BaseNPC_Hero:ClearLastHitMultikill` (`server`)
    pub fn clear_last_hit_multikill(self) { unsafe { raw::dota_m_CDOTA_BaseNPC_Hero_ClearLastHitMultikill(self.0) } }
    /// Value is stored in PlayerResource.
    ///
    /// VScript: `CDOTA_BaseNPC_Hero:ClearLastHitStreak` (`server`)
    pub fn clear_last_hit_streak(self) { unsafe { raw::dota_m_CDOTA_BaseNPC_Hero_ClearLastHitStreak(self.0) } }
    /// Value is stored in PlayerResource.
    ///
    /// VScript: `CDOTA_BaseNPC_Hero:ClearStreak` (`server`)
    pub fn clear_streak(self) { unsafe { raw::dota_m_CDOTA_BaseNPC_Hero_ClearStreak(self.0) } }
    /// Gets the current unspent ability points.
    ///
    /// VScript: `CDOTA_BaseNPC_Hero:GetAbilityPoints` (`server`)
    pub fn get_ability_points(self) -> i32 { unsafe { raw::dota_m_CDOTA_BaseNPC_Hero_GetAbilityPoints(self.0) } }
    /// VScript: `CDOTA_BaseNPC_Hero:GetAgility` (`both`)
    pub fn get_agility(self) -> f32 { unsafe { raw::dota_m_CDOTA_BaseNPC_Hero_GetAgility(self.0) } }
    /// VScript: `CDOTA_BaseNPC_Hero:GetAgilityGain` (`server`)
    pub fn get_agility_gain(self) -> f32 { unsafe { raw::dota_m_CDOTA_BaseNPC_Hero_GetAgilityGain(self.0) } }
    /// Value is stored in PlayerResource.
    ///
    /// VScript: `CDOTA_BaseNPC_Hero:GetAssists` (`server`)
    pub fn get_assists(self) -> i32 { unsafe { raw::dota_m_CDOTA_BaseNPC_Hero_GetAssists(self.0) } }
    /// VScript: `CDOTA_BaseNPC_Hero:GetAttacker` (`server`)
    pub fn get_attacker(self, nIndex: i32) -> i32 { unsafe { raw::dota_m_CDOTA_BaseNPC_Hero_GetAttacker(self.0, nIndex) } }
    /// VScript: `CDOTA_BaseNPC_Hero:GetBaseAgility` (`server`)
    pub fn get_base_agility(self) -> f32 { unsafe { raw::dota_m_CDOTA_BaseNPC_Hero_GetBaseAgility(self.0) } }
    /// VScript: `CDOTA_BaseNPC_Hero:GetBaseIntellect` (`server`)
    pub fn get_base_intellect(self) -> f32 { unsafe { raw::dota_m_CDOTA_BaseNPC_Hero_GetBaseIntellect(self.0) } }
    /// Returns the base mana regen.
    ///
    /// VScript: `CDOTA_BaseNPC_Hero:GetBaseManaRegen` (`server`)
    pub fn get_base_mana_regen(self) -> f32 { unsafe { raw::dota_m_CDOTA_BaseNPC_Hero_GetBaseManaRegen(self.0) } }
    /// VScript: `CDOTA_BaseNPC_Hero:GetBaseStrength` (`server`)
    pub fn get_base_strength(self) -> f32 { unsafe { raw::dota_m_CDOTA_BaseNPC_Hero_GetBaseStrength(self.0) } }
    /// VScript: `CDOTA_BaseNPC_Hero:GetBonusDamageFromPrimaryStat` (`server`)
    pub fn get_bonus_damage_from_primary_stat(self) -> i32 { unsafe { raw::dota_m_CDOTA_BaseNPC_Hero_GetBonusDamageFromPrimaryStat(self.0) } }
    /// Return float value for the amount of time left on cooldown for this hero's buyback.
    ///
    /// VScript: `CDOTA_BaseNPC_Hero:GetBuybackCooldownTime` (`server`)
    pub fn get_buyback_cooldown_time(self) -> f32 { unsafe { raw::dota_m_CDOTA_BaseNPC_Hero_GetBuybackCooldownTime(self.0) } }
    /// Return integer value for the gold cost of a buyback.
    ///
    /// VScript: `CDOTA_BaseNPC_Hero:GetBuybackCost` (`server`)
    pub fn get_buyback_cost(self) -> i32 { unsafe { raw::dota_m_CDOTA_BaseNPC_Hero_GetBuybackCost(self.0) } }
    /// Returns the amount of time gold gain is limited after buying back.
    ///
    /// VScript: `CDOTA_BaseNPC_Hero:GetBuybackGoldLimitTime` (`server`)
    pub fn get_buyback_gold_limit_time(self) -> f32 { unsafe { raw::dota_m_CDOTA_BaseNPC_Hero_GetBuybackGoldLimitTime(self.0) } }
    /// Returns the amount of XP.
    ///
    /// VScript: `CDOTA_BaseNPC_Hero:GetCurrentXP` (`server`)
    pub fn get_current_xp(self) -> i32 { unsafe { raw::dota_m_CDOTA_BaseNPC_Hero_GetCurrentXP(self.0) } }
    /// VScript: `CDOTA_BaseNPC_Hero:GetDeathGoldCost` (`server`)
    pub fn get_death_gold_cost(self) -> i32 { unsafe { raw::dota_m_CDOTA_BaseNPC_Hero_GetDeathGoldCost(self.0) } }
    /// Value is stored in PlayerResource.
    ///
    /// VScript: `CDOTA_BaseNPC_Hero:GetDeaths` (`server`)
    pub fn get_deaths(self) -> i32 { unsafe { raw::dota_m_CDOTA_BaseNPC_Hero_GetDeaths(self.0) } }
    /// Value is stored in PlayerResource.
    ///
    /// VScript: `CDOTA_BaseNPC_Hero:GetDenies` (`server`)
    pub fn get_denies(self) -> i32 { unsafe { raw::dota_m_CDOTA_BaseNPC_Hero_GetDenies(self.0) } }
    /// Returns gold amount for the player owning this hero.
    ///
    /// VScript: `CDOTA_BaseNPC_Hero:GetGold` (`server`)
    pub fn get_gold(self) -> i32 { unsafe { raw::dota_m_CDOTA_BaseNPC_Hero_GetGold(self.0) } }
    /// VScript: `CDOTA_BaseNPC_Hero:GetHeroFacetID` (`both`)
    pub fn get_hero_facet_id(self) -> i32 { unsafe { raw::dota_m_CDOTA_BaseNPC_Hero_GetHeroFacetID(self.0) } }
    /// VScript: `CDOTA_BaseNPC_Hero:GetHeroID` (`server`)
    pub fn get_hero_id(self) -> i32 { unsafe { raw::dota_m_CDOTA_BaseNPC_Hero_GetHeroID(self.0) } }
    /// VScript: `CDOTA_BaseNPC_Hero:GetIntellect` (`both`)
    pub fn get_intellect(self, bSkipNoConsume: bool) -> f32 { unsafe { raw::dota_m_CDOTA_BaseNPC_Hero_GetIntellect(self.0, if bSkipNoConsume { 1 } else { 0 }) } }
    /// VScript: `CDOTA_BaseNPC_Hero:GetIntellectGain` (`server`)
    pub fn get_intellect_gain(self) -> f32 { unsafe { raw::dota_m_CDOTA_BaseNPC_Hero_GetIntellectGain(self.0) } }
    /// Value is stored in PlayerResource.
    ///
    /// VScript: `CDOTA_BaseNPC_Hero:GetKills` (`server`)
    pub fn get_kills(self) -> i32 { unsafe { raw::dota_m_CDOTA_BaseNPC_Hero_GetKills(self.0) } }
    /// Value is stored in PlayerResource.
    ///
    /// VScript: `CDOTA_BaseNPC_Hero:GetLastHits` (`server`)
    pub fn get_last_hits(self) -> i32 { unsafe { raw::dota_m_CDOTA_BaseNPC_Hero_GetLastHits(self.0) } }
    /// VScript: `CDOTA_BaseNPC_Hero:GetMostRecentDamageTime` (`server`)
    pub fn get_most_recent_damage_time(self) -> f32 { unsafe { raw::dota_m_CDOTA_BaseNPC_Hero_GetMostRecentDamageTime(self.0) } }
    /// VScript: `CDOTA_BaseNPC_Hero:GetMultipleKillCount` (`server`)
    pub fn get_multiple_kill_count(self) -> i32 { unsafe { raw::dota_m_CDOTA_BaseNPC_Hero_GetMultipleKillCount(self.0) } }
    /// VScript: `CDOTA_BaseNPC_Hero:GetNumAttackers` (`server`)
    pub fn get_num_attackers(self) -> i32 { unsafe { raw::dota_m_CDOTA_BaseNPC_Hero_GetNumAttackers(self.0) } }
    /// VScript: `CDOTA_BaseNPC_Hero:GetNumItemsInInventory` (`server`)
    pub fn get_num_items_in_inventory(self) -> i32 { unsafe { raw::dota_m_CDOTA_BaseNPC_Hero_GetNumItemsInInventory(self.0) } }
    /// VScript: `CDOTA_BaseNPC_Hero:GetNumItemsInStash` (`server`)
    pub fn get_num_items_in_stash(self) -> i32 { unsafe { raw::dota_m_CDOTA_BaseNPC_Hero_GetNumItemsInStash(self.0) } }
    /// Returns player ID of the player owning this hero.
    ///
    /// VScript: `CDOTA_BaseNPC_Hero:GetPlayerID` (`server`)
    pub fn get_player_id(self) -> i32 { unsafe { raw::dota_m_CDOTA_BaseNPC_Hero_GetPlayerID(self.0) } }
    /// VScript: `CDOTA_BaseNPC_Hero:GetPrimaryAttribute` (`server`)
    pub fn get_primary_attribute(self) -> i32 { unsafe { raw::dota_m_CDOTA_BaseNPC_Hero_GetPrimaryAttribute(self.0) } }
    /// VScript: `CDOTA_BaseNPC_Hero:GetPrimaryStatValue` (`server`)
    pub fn get_primary_stat_value(self) -> f32 { unsafe { raw::dota_m_CDOTA_BaseNPC_Hero_GetPrimaryStatValue(self.0) } }
    /// If hero is under Replicate effect, returns original hero entity.
    ///
    /// VScript: `CDOTA_BaseNPC_Hero:GetReplicatingOtherHero` (`server`)
    pub fn get_replicating_other_hero(self) -> Entity { Entity(unsafe { raw::dota_m_CDOTA_BaseNPC_Hero_GetReplicatingOtherHero(self.0) }) }
    /// VScript: `CDOTA_BaseNPC_Hero:GetRespawnTime` (`server`)
    pub fn get_respawn_time(self) -> f32 { unsafe { raw::dota_m_CDOTA_BaseNPC_Hero_GetRespawnTime(self.0) } }
    /// Is this hero prevented from respawning?
    ///
    /// VScript: `CDOTA_BaseNPC_Hero:GetRespawnsDisabled` (`server`)
    pub fn get_respawns_disabled(self) -> bool { unsafe { raw::dota_m_CDOTA_BaseNPC_Hero_GetRespawnsDisabled(self.0) != 0 } }
    /// Value is stored in PlayerResource.
    ///
    /// VScript: `CDOTA_BaseNPC_Hero:GetStreak` (`server`)
    pub fn get_streak(self) -> i32 { unsafe { raw::dota_m_CDOTA_BaseNPC_Hero_GetStreak(self.0) } }
    /// VScript: `CDOTA_BaseNPC_Hero:GetStrength` (`both`)
    pub fn get_strength(self) -> f32 { unsafe { raw::dota_m_CDOTA_BaseNPC_Hero_GetStrength(self.0) } }
    /// VScript: `CDOTA_BaseNPC_Hero:GetStrengthGain` (`server`)
    pub fn get_strength_gain(self) -> f32 { unsafe { raw::dota_m_CDOTA_BaseNPC_Hero_GetStrengthGain(self.0) } }
    /// VScript: `CDOTA_BaseNPC_Hero:GetTimeUntilRespawn` (`server`)
    pub fn get_time_until_respawn(self) -> f32 { unsafe { raw::dota_m_CDOTA_BaseNPC_Hero_GetTimeUntilRespawn(self.0) } }
    /// Get wearable entity in slot (slot).
    ///
    /// VScript: `CDOTA_BaseNPC_Hero:GetTogglableWearable` (`server`)
    pub fn get_togglable_wearable(self, nSlotType: i32) -> Entity { Entity(unsafe { raw::dota_m_CDOTA_BaseNPC_Hero_GetTogglableWearable(self.0, nSlotType) }) }
    /// VScript: `CDOTA_BaseNPC_Hero:HasAnyAvailableInventorySpace` (`server`)
    pub fn has_any_available_inventory_space(self) -> bool { unsafe { raw::dota_m_CDOTA_BaseNPC_Hero_HasAnyAvailableInventorySpace(self.0) != 0 } }
    /// VScript: `CDOTA_BaseNPC_Hero:HasOwnerAbandoned` (`server`)
    pub fn has_owner_abandoned(self) -> bool { unsafe { raw::dota_m_CDOTA_BaseNPC_Hero_HasOwnerAbandoned(self.0) != 0 } }
    /// VScript: `CDOTA_BaseNPC_Hero:HasRoomForItem` (`server`)
    pub fn has_room_for_item(self, pItemName: &str, bIncludeStashCombines: bool, bAllowSelling: bool) -> i32 { unsafe { raw::dota_m_CDOTA_BaseNPC_Hero_HasRoomForItem(self.0, pItemName.as_ptr(), pItemName.len(), if bIncludeStashCombines { 1 } else { 0 }, if bAllowSelling { 1 } else { 0 }) } }
    /// Levels up the hero, true or false to play effects.
    ///
    /// VScript: `CDOTA_BaseNPC_Hero:HeroLevelUp` (`server`)
    pub fn hero_level_up(self, bPlayEffects: bool) { unsafe { raw::dota_m_CDOTA_BaseNPC_Hero_HeroLevelUp(self.0, if bPlayEffects { 1 } else { 0 }) } }
    /// Value is stored in PlayerResource.
    ///
    /// VScript: `CDOTA_BaseNPC_Hero:IncrementAssists` (`server`)
    pub fn increment_assists(self, iKillerID: i32) { unsafe { raw::dota_m_CDOTA_BaseNPC_Hero_IncrementAssists(self.0, iKillerID) } }
    /// Value is stored in PlayerResource.
    ///
    /// VScript: `CDOTA_BaseNPC_Hero:IncrementDeaths` (`server`)
    pub fn increment_deaths(self, iKillerID: i32) { unsafe { raw::dota_m_CDOTA_BaseNPC_Hero_IncrementDeaths(self.0, iKillerID) } }
    /// Value is stored in PlayerResource.
    ///
    /// VScript: `CDOTA_BaseNPC_Hero:IncrementDenies` (`server`)
    pub fn increment_denies(self) { unsafe { raw::dota_m_CDOTA_BaseNPC_Hero_IncrementDenies(self.0) } }
    /// Passed ID is for the victim, killer ID is ID of the current hero.  Value is stored in PlayerResource.
    ///
    /// VScript: `CDOTA_BaseNPC_Hero:IncrementKills` (`server`)
    pub fn increment_kills(self, iVictimID: i32) { unsafe { raw::dota_m_CDOTA_BaseNPC_Hero_IncrementKills(self.0, iVictimID) } }
    /// Value is stored in PlayerResource.
    ///
    /// VScript: `CDOTA_BaseNPC_Hero:IncrementLastHitMultikill` (`server`)
    pub fn increment_last_hit_multikill(self) { unsafe { raw::dota_m_CDOTA_BaseNPC_Hero_IncrementLastHitMultikill(self.0) } }
    /// Value is stored in PlayerResource.
    ///
    /// VScript: `CDOTA_BaseNPC_Hero:IncrementLastHitStreak` (`server`)
    pub fn increment_last_hit_streak(self) { unsafe { raw::dota_m_CDOTA_BaseNPC_Hero_IncrementLastHitStreak(self.0) } }
    /// Value is stored in PlayerResource.
    ///
    /// VScript: `CDOTA_BaseNPC_Hero:IncrementLastHits` (`server`)
    pub fn increment_last_hits(self) { unsafe { raw::dota_m_CDOTA_BaseNPC_Hero_IncrementLastHits(self.0) } }
    /// Value is stored in PlayerResource.
    ///
    /// VScript: `CDOTA_BaseNPC_Hero:IncrementNearbyCreepDeaths` (`server`)
    pub fn increment_nearby_creep_deaths(self) { unsafe { raw::dota_m_CDOTA_BaseNPC_Hero_IncrementNearbyCreepDeaths(self.0) } }
    /// Value is stored in PlayerResource.
    ///
    /// VScript: `CDOTA_BaseNPC_Hero:IncrementStreak` (`server`)
    pub fn increment_streak(self) { unsafe { raw::dota_m_CDOTA_BaseNPC_Hero_IncrementStreak(self.0) } }
    /// VScript: `CDOTA_BaseNPC_Hero:IsBuybackDisabledByDevilsBargain` (`server`)
    pub fn is_buyback_disabled_by_devils_bargain(self) -> bool { unsafe { raw::dota_m_CDOTA_BaseNPC_Hero_IsBuybackDisabledByDevilsBargain(self.0) != 0 } }
    /// VScript: `CDOTA_BaseNPC_Hero:IsStashEnabled` (`server`)
    pub fn is_stash_enabled(self) -> bool { unsafe { raw::dota_m_CDOTA_BaseNPC_Hero_IsStashEnabled(self.0) != 0 } }
    /// VScript: `CDOTA_BaseNPC_Hero:KilledHero` (`server`)
    pub fn killed_hero(self, hHero: Entity, hInflictor: Entity) { unsafe { raw::dota_m_CDOTA_BaseNPC_Hero_KilledHero(self.0, hHero.0, hInflictor.0) } }
    /// Adds passed value to base attribute value, then calls CalculateStatBonus.
    ///
    /// VScript: `CDOTA_BaseNPC_Hero:ModifyAgility` (`server`)
    pub fn modify_agility(self, flNewAgility: f32) { unsafe { raw::dota_m_CDOTA_BaseNPC_Hero_ModifyAgility(self.0, flNewAgility) } }
    /// Gives this hero some gold.
    ///
    /// VScript: `CDOTA_BaseNPC_Hero:ModifyGold` (`server`)
    pub fn modify_gold(self, iGoldChange: i32, bReliable: bool, iReason: i32) -> i32 { unsafe { raw::dota_m_CDOTA_BaseNPC_Hero_ModifyGold(self.0, iGoldChange, if bReliable { 1 } else { 0 }, iReason) } }
    /// Gives this hero some gold, using the gold filter if extra filtering is on.
    ///
    /// VScript: `CDOTA_BaseNPC_Hero:ModifyGoldFiltered` (`server`)
    pub fn modify_gold_filtered(self, iGoldChange: i32, bReliabe: bool, iReason: i32) -> i32 { unsafe { raw::dota_m_CDOTA_BaseNPC_Hero_ModifyGoldFiltered(self.0, iGoldChange, if bReliabe { 1 } else { 0 }, iReason) } }
    /// Adds passed value to base attribute value, then calls CalculateStatBonus.
    ///
    /// VScript: `CDOTA_BaseNPC_Hero:ModifyIntellect` (`server`)
    pub fn modify_intellect(self, flNewIntellect: f32) { unsafe { raw::dota_m_CDOTA_BaseNPC_Hero_ModifyIntellect(self.0, flNewIntellect) } }
    /// Adds passed value to base attribute value, then calls CalculateStatBonus.
    ///
    /// VScript: `CDOTA_BaseNPC_Hero:ModifyStrength` (`server`)
    pub fn modify_strength(self, flNewStrength: f32) { unsafe { raw::dota_m_CDOTA_BaseNPC_Hero_ModifyStrength(self.0, flNewStrength) } }
    /// VScript: `CDOTA_BaseNPC_Hero:PerformTaunt` (`server`)
    pub fn perform_taunt(self) { unsafe { raw::dota_m_CDOTA_BaseNPC_Hero_PerformTaunt(self.0) } }
    /// VScript: `CDOTA_BaseNPC_Hero:RecordLastHit` (`server`)
    pub fn record_last_hit(self) { unsafe { raw::dota_m_CDOTA_BaseNPC_Hero_RecordLastHit(self.0) } }
    /// Respawn this hero.
    ///
    /// VScript: `CDOTA_BaseNPC_Hero:RespawnHero` (`server`)
    pub fn respawn_hero(self, bBuyBack: bool, bRespawnPenalty: bool) { unsafe { raw::dota_m_CDOTA_BaseNPC_Hero_RespawnHero(self.0, if bBuyBack { 1 } else { 0 }, if bRespawnPenalty { 1 } else { 0 }) } }
    /// Sets the current unspent ability points.
    ///
    /// VScript: `CDOTA_BaseNPC_Hero:SetAbilityPoints` (`server`)
    pub fn set_ability_points(self, iPoints: i32) { unsafe { raw::dota_m_CDOTA_BaseNPC_Hero_SetAbilityPoints(self.0, iPoints) } }
    /// VScript: `CDOTA_BaseNPC_Hero:SetBaseAgility` (`server`)
    pub fn set_base_agility(self, flAgility: f32) { unsafe { raw::dota_m_CDOTA_BaseNPC_Hero_SetBaseAgility(self.0, flAgility) } }
    /// VScript: `CDOTA_BaseNPC_Hero:SetBaseIntellect` (`server`)
    pub fn set_base_intellect(self, flIntellect: f32) { unsafe { raw::dota_m_CDOTA_BaseNPC_Hero_SetBaseIntellect(self.0, flIntellect) } }
    /// VScript: `CDOTA_BaseNPC_Hero:SetBaseStrength` (`server`)
    pub fn set_base_strength(self, flStrength: f32) { unsafe { raw::dota_m_CDOTA_BaseNPC_Hero_SetBaseStrength(self.0, flStrength) } }
    /// VScript: `CDOTA_BaseNPC_Hero:SetBotDifficulty` (`server`)
    pub fn set_bot_difficulty(self, nDifficulty: i32) { unsafe { raw::dota_m_CDOTA_BaseNPC_Hero_SetBotDifficulty(self.0, nDifficulty) } }
    /// VScript: `CDOTA_BaseNPC_Hero:SetBuyBackDisabledByDevilsBargain` (`server`)
    pub fn set_buy_back_disabled_by_devils_bargain(self, bBuybackDisabled: bool) { unsafe { raw::dota_m_CDOTA_BaseNPC_Hero_SetBuyBackDisabledByDevilsBargain(self.0, if bBuybackDisabled { 1 } else { 0 }) } }
    /// Sets the buyback cooldown time.
    ///
    /// VScript: `CDOTA_BaseNPC_Hero:SetBuybackCooldownTime` (`server`)
    pub fn set_buyback_cooldown_time(self, flTime: f32) { unsafe { raw::dota_m_CDOTA_BaseNPC_Hero_SetBuybackCooldownTime(self.0, flTime) } }
    /// Set the amount of time gold gain is limited after buying back.
    ///
    /// VScript: `CDOTA_BaseNPC_Hero:SetBuybackGoldLimitTime` (`server`)
    pub fn set_buyback_gold_limit_time(self, flTime: f32) { unsafe { raw::dota_m_CDOTA_BaseNPC_Hero_SetBuybackGoldLimitTime(self.0, flTime) } }
    /// Sets a custom experience value for this hero.  Note, GameRules boolean must be set for this to work!
    ///
    /// VScript: `CDOTA_BaseNPC_Hero:SetCustomDeathXP` (`server`)
    pub fn set_custom_death_xp(self, iValue: i32) { unsafe { raw::dota_m_CDOTA_BaseNPC_Hero_SetCustomDeathXP(self.0, iValue) } }
    /// Sets the gold amount for the player owning this hero.
    ///
    /// VScript: `CDOTA_BaseNPC_Hero:SetGold` (`server`)
    pub fn set_gold(self, iGold: i32, bReliable: bool) { unsafe { raw::dota_m_CDOTA_BaseNPC_Hero_SetGold(self.0, iGold, if bReliable { 1 } else { 0 }) } }
    /// VScript: `CDOTA_BaseNPC_Hero:SetPlayerID` (`server`)
    pub fn set_player_id(self, iPlayerID: i32) { unsafe { raw::dota_m_CDOTA_BaseNPC_Hero_SetPlayerID(self.0, iPlayerID) } }
    /// Set this hero's primary attribute value.
    ///
    /// VScript: `CDOTA_BaseNPC_Hero:SetPrimaryAttribute` (`server`)
    pub fn set_primary_attribute(self, nPrimaryAttribute: i32) { unsafe { raw::dota_m_CDOTA_BaseNPC_Hero_SetPrimaryAttribute(self.0, nPrimaryAttribute) } }
    /// VScript: `CDOTA_BaseNPC_Hero:SetRespawnPosition` (`server`)
    pub fn set_respawn_position(self, vOrigin: Vec3) { unsafe { raw::dota_m_CDOTA_BaseNPC_Hero_SetRespawnPosition(self.0, vOrigin.x, vOrigin.y, vOrigin.z) } }
    /// Prevent this hero from respawning.
    ///
    /// VScript: `CDOTA_BaseNPC_Hero:SetRespawnsDisabled` (`server`)
    pub fn set_respawns_disabled(self, bDisableRespawns: bool) { unsafe { raw::dota_m_CDOTA_BaseNPC_Hero_SetRespawnsDisabled(self.0, if bDisableRespawns { 1 } else { 0 }) } }
    /// VScript: `CDOTA_BaseNPC_Hero:SetStashEnabled` (`server`)
    pub fn set_stash_enabled(self, bEnabled: bool) { unsafe { raw::dota_m_CDOTA_BaseNPC_Hero_SetStashEnabled(self.0, if bEnabled { 1 } else { 0 }) } }
    /// VScript: `CDOTA_BaseNPC_Hero:SetTimeUntilRespawn` (`server`)
    pub fn set_time_until_respawn(self, time: f32) { unsafe { raw::dota_m_CDOTA_BaseNPC_Hero_SetTimeUntilRespawn(self.0, time) } }
    /// VScript: `CDOTA_BaseNPC_Hero:ShouldDoFlyHeightVisual` (`server`)
    pub fn should_do_fly_height_visual(self) -> bool { unsafe { raw::dota_m_CDOTA_BaseNPC_Hero_ShouldDoFlyHeightVisual(self.0) != 0 } }
    /// VScript: `CDOTA_BaseNPC_Hero:SpendGold` (`server`)
    pub fn spend_gold(self, iCost: i32, iReason: i32) { unsafe { raw::dota_m_CDOTA_BaseNPC_Hero_SpendGold(self.0, iCost, iReason) } }
    /// This upgrades the passed ability if it exists and the hero has enough ability points.
    ///
    /// VScript: `CDOTA_BaseNPC_Hero:UpgradeAbility` (`server`)
    pub fn upgrade_ability(self, hAbility: Entity) { unsafe { raw::dota_m_CDOTA_BaseNPC_Hero_UpgradeAbility(self.0, hAbility.0) } }
    /// VScript: `CDOTA_BaseNPC_Hero:WillReincarnate` (`server`)
    pub fn will_reincarnate(self) -> bool { unsafe { raw::dota_m_CDOTA_BaseNPC_Hero_WillReincarnate(self.0) != 0 } }
    /// Get the DOTA_SHOP_TYPE.
    ///
    /// VScript: `CDOTA_BaseNPC_Shop:GetShopType` (`server`)
    pub fn get_shop_type(self) -> i32 { unsafe { raw::dota_m_CDOTA_BaseNPC_Shop_GetShopType(self.0) } }
    /// Set the DOTA_SHOP_TYPE.
    ///
    /// VScript: `CDOTA_BaseNPC_Shop:SetShopType` (`server`)
    pub fn set_shop_type(self, eShopType: i32) { unsafe { raw::dota_m_CDOTA_BaseNPC_Shop_SetShopType(self.0, eShopType) } }
    /// Set the animation sequence for this entity.
    ///
    /// VScript: `CDOTA_BaseNPC_Trap_Ward:SetAnimation` (`server`)
    pub fn set_animation(self, pAnimation: &str) { unsafe { raw::dota_m_CDOTA_BaseNPC_Trap_Ward_SetAnimation(self.0, pAnimation.as_ptr(), pAnimation.len()) } }
    /// The name of the ability used when triggering interaction on the outpost.
    ///
    /// VScript: `CDOTA_BaseNPC_Watch_Tower:SetInteractAbilityName` (`server`)
    pub fn set_interact_ability_name(self, pszInteractAbilityName: &str) { unsafe { raw::dota_m_CDOTA_BaseNPC_Watch_Tower_SetInteractAbilityName(self.0, pszInteractAbilityName.as_ptr(), pszInteractAbilityName.len()) } }
    /// Returns the duration in seconds of the active sequence.
    ///
    /// VScript: `CBaseAnimatingActivity:ActiveSequenceDuration` (`server`)
    pub fn active_sequence_duration(self) -> f32 { unsafe { raw::dota_m_CBaseAnimatingActivity_ActiveSequenceDuration(self.0) } }
    /// Get the cycle of the animation.
    ///
    /// VScript: `CBaseAnimatingActivity:GetCycle` (`server`)
    pub fn get_cycle(self) -> f32 { unsafe { raw::dota_m_CBaseAnimatingActivity_GetCycle(self.0) } }
    /// Ask whether the main sequence is done playing.
    ///
    /// VScript: `CBaseAnimatingActivity:IsSequenceFinished` (`server`)
    pub fn is_sequence_finished(self) -> bool { unsafe { raw::dota_m_CBaseAnimatingActivity_IsSequenceFinished(self.0) != 0 } }
    /// Sets the active sequence by name, resetting the current cycle.
    ///
    /// VScript: `CBaseAnimatingActivity:ResetSequence` (`server`)
    pub fn reset_sequence(self, pSequenceName: &str) { unsafe { raw::dota_m_CBaseAnimatingActivity_ResetSequence(self.0, pSequenceName.as_ptr(), pSequenceName.len()) } }
    /// Returns the duration in seconds of the given sequence name.
    ///
    /// VScript: `CBaseAnimatingActivity:SequenceDuration` (`server`)
    pub fn sequence_duration(self, pSequenceName: &str) -> f32 { unsafe { raw::dota_m_CBaseAnimatingActivity_SequenceDuration(self.0, pSequenceName.as_ptr(), pSequenceName.len()) } }
    /// Set the cycle of the animation.
    ///
    /// VScript: `CBaseAnimatingActivity:SetCycle` (`server`)
    pub fn set_cycle(self, flCycle: f32) { unsafe { raw::dota_m_CBaseAnimatingActivity_SetCycle(self.0, flCycle) } }
    /// Set the specified pose parameter to the specified value.
    ///
    /// VScript: `CBaseAnimatingActivity:SetPoseParameter` (`server`)
    pub fn set_pose_parameter(self, szName: &str, fValue: f32) -> f32 { unsafe { raw::dota_m_CBaseAnimatingActivity_SetPoseParameter(self.0, szName.as_ptr(), szName.len(), fValue) } }
    /// Sets the active sequence by name, keeping the current cycle.
    ///
    /// VScript: `CBaseAnimatingActivity:SetSequence` (`server`)
    pub fn set_sequence(self, pSequenceName: &str) { unsafe { raw::dota_m_CBaseAnimatingActivity_SetSequence(self.0, pSequenceName.as_ptr(), pSequenceName.len()) } }
    /// Stop the current animation by setting playback rate to 0.0.
    ///
    /// VScript: `CBaseAnimatingActivity:StopAnimation` (`server`)
    pub fn stop_animation(self) { unsafe { raw::dota_m_CBaseAnimatingActivity_StopAnimation(self.0) } }
    /// Get the attachment id's angles as a p,y,r vector.
    ///
    /// VScript: `CBaseModelEntity:GetAttachmentAngles` (`server`)
    pub fn get_attachment_angles(self, iAttachment: i32) -> Vec3 { let mut out = [0.0f32; 3]; unsafe { raw::dota_m_CBaseModelEntity_GetAttachmentAngles(self.0, iAttachment, out.as_mut_ptr()) }; Vec3::new(out[0], out[1], out[2]) }
    /// Get the attachment id's forward vector.
    ///
    /// VScript: `CBaseModelEntity:GetAttachmentForward` (`server`)
    pub fn get_attachment_forward(self, iAttachment: i32) -> Vec3 { let mut out = [0.0f32; 3]; unsafe { raw::dota_m_CBaseModelEntity_GetAttachmentForward(self.0, iAttachment, out.as_mut_ptr()) }; Vec3::new(out[0], out[1], out[2]) }
    /// Get the material group hash of this entity.
    ///
    /// VScript: `CBaseModelEntity:GetMaterialGroupHash` (`server`)
    pub fn get_material_group_hash(self) -> i32 { unsafe { raw::dota_m_CBaseModelEntity_GetMaterialGroupHash(self.0) } }
    /// Get scale of entity's model.
    ///
    /// VScript: `CBaseModelEntity:GetModelScale` (`server`)
    pub fn get_model_scale(self) -> f32 { unsafe { raw::dota_m_CBaseModelEntity_GetModelScale(self.0) } }
    /// Get the alpha modulation of this entity.
    ///
    /// VScript: `CBaseModelEntity:GetRenderAlpha` (`both`)
    pub fn get_render_alpha(self) -> i32 { unsafe { raw::dota_m_CBaseModelEntity_GetRenderAlpha(self.0) } }
    /// Get the render color of the entity.
    ///
    /// VScript: `CBaseModelEntity:GetRenderColor` (`server`)
    pub fn get_render_color(self) -> Vec3 { let mut out = [0.0f32; 3]; unsafe { raw::dota_m_CBaseModelEntity_GetRenderColor(self.0, out.as_mut_ptr()) }; Vec3::new(out[0], out[1], out[2]) }
    /// Get the named attachment id.
    ///
    /// VScript: `CBaseModelEntity:ScriptLookupAttachment` (`server`)
    pub fn script_lookup_attachment(self, pAttachmentName: &str) -> i32 { unsafe { raw::dota_m_CBaseModelEntity_ScriptLookupAttachment(self.0, pAttachmentName.as_ptr(), pAttachmentName.len()) } }
    /// Sets a bodygroup.
    ///
    /// VScript: `CBaseModelEntity:SetBodygroup` (`server`)
    pub fn set_bodygroup(self, nBodyGroup: i32, nChoice: i32) { unsafe { raw::dota_m_CBaseModelEntity_SetBodygroup(self.0, nBodyGroup, nChoice) } }
    /// Sets a bodygroup by name.
    ///
    /// VScript: `CBaseModelEntity:SetBodygroupByName` (`server`)
    pub fn set_bodygroup_by_name(self, pName: &str, iValue: i32) { unsafe { raw::dota_m_CBaseModelEntity_SetBodygroupByName(self.0, pName.as_ptr(), pName.len(), iValue) } }
    /// Set the material group of this entity.
    ///
    /// VScript: `CBaseModelEntity:SetMaterialGroup` (`server`)
    pub fn set_material_group(self, pMaterialGroup: &str) { unsafe { raw::dota_m_CBaseModelEntity_SetMaterialGroup(self.0, pMaterialGroup.as_ptr(), pMaterialGroup.len()) } }
    /// Set the material group hash of this entity.
    ///
    /// VScript: `CBaseModelEntity:SetMaterialGroupHash` (`server`)
    pub fn set_material_group_hash(self, nHash: i32) { unsafe { raw::dota_m_CBaseModelEntity_SetMaterialGroupHash(self.0, nHash) } }
    /// VScript: `CBaseModelEntity:SetModel` (`server`)
    pub fn set_model(self, pModelName: &str) { unsafe { raw::dota_m_CBaseModelEntity_SetModel(self.0, pModelName.as_ptr(), pModelName.len()) } }
    /// Set scale of entity's model.
    ///
    /// VScript: `CBaseModelEntity:SetModelScale` (`server`)
    pub fn set_model_scale(self, flScale: f32) { unsafe { raw::dota_m_CBaseModelEntity_SetModelScale(self.0, flScale) } }
    /// Set the alpha modulation of this entity.
    ///
    /// VScript: `CBaseModelEntity:SetRenderAlpha` (`server`)
    pub fn set_render_alpha(self, nAlpha: i32) { unsafe { raw::dota_m_CBaseModelEntity_SetRenderAlpha(self.0, nAlpha) } }
    /// Sets the render color of the entity.
    ///
    /// VScript: `CBaseModelEntity:SetRenderColor` (`server`)
    pub fn set_render_color(self, r: i32, g: i32, b: i32) { unsafe { raw::dota_m_CBaseModelEntity_SetRenderColor(self.0, r, g, b) } }
    /// Sets the render mode of the entity.
    ///
    /// VScript: `CBaseModelEntity:SetRenderMode` (`server`)
    pub fn set_render_mode(self, nMode: i32) { unsafe { raw::dota_m_CBaseModelEntity_SetRenderMode(self.0, nMode) } }
    /// Set a single mesh group for this entity.
    ///
    /// VScript: `CBaseModelEntity:SetSingleMeshGroup` (`server`)
    pub fn set_single_mesh_group(self, pMeshGroupName: &str) { unsafe { raw::dota_m_CBaseModelEntity_SetSingleMeshGroup(self.0, pMeshGroupName.as_ptr(), pMeshGroupName.len()) } }
    /// VScript: `CBaseModelEntity:SetSize` (`server`)
    pub fn set_size(self, mins: Vec3, maxs: Vec3) { unsafe { raw::dota_m_CBaseModelEntity_SetSize(self.0, mins.x, mins.y, mins.z, maxs.x, maxs.y, maxs.z) } }
    /// VScript: `CBaseModelEntity:SetSkin` (`server`)
    pub fn set_skin(self, iSkin: i32) { unsafe { raw::dota_m_CBaseModelEntity_SetSkin(self.0, iSkin) } }
    /// Returns the pawn for this controller.
    ///
    /// VScript: `CBasePlayerController:GetPawn` (`server`)
    pub fn get_pawn(self) -> Entity { Entity(unsafe { raw::dota_m_CBasePlayerController_GetPawn(self.0) }) }
    /// Returns the controller for this pawn.
    ///
    /// VScript: `CBasePlayerPawn:GetController` (`server`)
    pub fn get_controller(self) -> Entity { Entity(unsafe { raw::dota_m_CBasePlayerPawn_GetController(self.0) }) }
    /// Gets the number of weapons currently equipped.
    ///
    /// VScript: `CBasePlayerPawn:GetWeaponCount` (`server`)
    pub fn get_weapon_count(self) -> i32 { unsafe { raw::dota_m_CBasePlayerPawn_GetWeaponCount(self.0) } }
    /// Returns true if the player is in noclip mode.
    ///
    /// VScript: `CBasePlayerPawn:IsNoclipping` (`server`)
    pub fn is_noclipping(self) -> bool { unsafe { raw::dota_m_CBasePlayerPawn_IsNoclipping(self.0) != 0 } }
    /// Disable's the trigger.
    ///
    /// VScript: `CBaseTrigger:Disable` (`server`)
    pub fn disable(self) { unsafe { raw::dota_m_CBaseTrigger_Disable(self.0) } }
    /// Enable the trigger.
    ///
    /// VScript: `CBaseTrigger:Enable` (`server`)
    pub fn enable(self) { unsafe { raw::dota_m_CBaseTrigger_Enable(self.0) } }
    /// Checks whether the passed entity is touching the trigger.
    ///
    /// VScript: `CBaseTrigger:IsTouching` (`server`)
    pub fn is_touching(self, hEnt: Entity) -> bool { unsafe { raw::dota_m_CBaseTrigger_IsTouching(self.0, hEnt.0) != 0 } }
    /// Add linear and angular velocity to the physics object.
    ///
    /// VScript: `CBodyComponent:AddVelocity` (`both`)
    pub fn add_velocity(self, arg1: Vec3, arg2: Vec3) { unsafe { raw::dota_m_CBodyComponent_AddVelocity(self.0, arg1.x, arg1.y, arg1.z, arg2.x, arg2.y, arg2.z) } }
    /// Detach from its parent.
    ///
    /// VScript: `CBodyComponent:DetachFromParent` (`both`)
    pub fn detach_from_parent(self) { unsafe { raw::dota_m_CBodyComponent_DetachFromParent(self.0) } }
    /// Is attached to parent.
    ///
    /// VScript: `CBodyComponent:IsAttachedToParent` (`both`)
    pub fn is_attached_to_parent(self) -> bool { unsafe { raw::dota_m_CBodyComponent_IsAttachedToParent(self.0) != 0 } }
    /// Register a callback to be called when a particular custom event arrives. Returns a listener ID that can be used to unregister later.
    ///
    /// VScript: `CCustomGameEventManager:RegisterListener` (`server`)
    pub fn register_listener(self, arg1: &str, arg2: Entity) -> i32 { unsafe { raw::dota_m_CCustomGameEventManager_RegisterListener(self.0, arg1.as_ptr(), arg1.len(), arg2.0) } }
    /// VScript: `CCustomGameEventManager:Send_ServerToAllClients` (`server`)
    pub fn send_server_to_all_clients(self, string_EventName: &str, table_EventData: Entity) { unsafe { raw::dota_m_CCustomGameEventManager_Send_ServerToAllClients(self.0, string_EventName.as_ptr(), string_EventName.len(), table_EventData.0) } }
    /// VScript: `CCustomGameEventManager:Send_ServerToPlayer` (`server`)
    pub fn send_server_to_player(self, Entity_Player: Entity, string_EventName: &str, table_EventData: Entity) { unsafe { raw::dota_m_CCustomGameEventManager_Send_ServerToPlayer(self.0, Entity_Player.0, string_EventName.as_ptr(), string_EventName.len(), table_EventData.0) } }
    /// VScript: `CCustomGameEventManager:Send_ServerToTeam` (`server`)
    pub fn send_server_to_team(self, int_TeamNumber: i32, string_EventName: &str, table_EventData: Entity) { unsafe { raw::dota_m_CCustomGameEventManager_Send_ServerToTeam(self.0, int_TeamNumber, string_EventName.as_ptr(), string_EventName.len(), table_EventData.0) } }
    /// Unregister a specific listener.
    ///
    /// VScript: `CCustomGameEventManager:UnregisterListener` (`server`)
    pub fn unregister_listener(self, arg1: i32) { unsafe { raw::dota_m_CCustomGameEventManager_UnregisterListener(self.0, arg1) } }
    /// VScript: `CCustomNetTableManager:SetTableValue` (`server`)
    pub fn set_table_value(self, string_TableName: &str, string_KeyName: &str, script_table_Value: Entity) -> bool { unsafe { raw::dota_m_CCustomNetTableManager_SetTableValue(self.0, string_TableName.as_ptr(), string_TableName.len(), string_KeyName.as_ptr(), string_KeyName.len(), script_table_Value.0) != 0 } }
    /// VScript: `CDOTABaseAbility:CastAbility` (`server`)
    pub fn cast_ability(self) -> bool { unsafe { raw::dota_m_CDOTABaseAbility_CastAbility(self.0) != 0 } }
    /// VScript: `CDOTABaseAbility:ContinueCasting` (`server`)
    pub fn continue_casting(self) -> bool { unsafe { raw::dota_m_CDOTABaseAbility_ContinueCasting(self.0) != 0 } }
    /// VScript: `CDOTABaseAbility:CreateVisibilityNode` (`server`)
    pub fn create_visibility_node(self, vLocation: Vec3, fRadius: f32, fDuration: f32) { unsafe { raw::dota_m_CDOTABaseAbility_CreateVisibilityNode(self.0, vLocation.x, vLocation.y, vLocation.z, fRadius, fDuration) } }
    /// VScript: `CDOTABaseAbility:DecrementModifierRefCount` (`server`)
    pub fn decrement_modifier_ref_count(self) { unsafe { raw::dota_m_CDOTABaseAbility_DecrementModifierRefCount(self.0) } }
    /// VScript: `CDOTABaseAbility:EnableAbilityChargesOnTalentUpgrade` (`server`)
    pub fn enable_ability_charges_on_talent_upgrade(self, hAbility: Entity, pszTalentName: &str) { unsafe { raw::dota_m_CDOTABaseAbility_EnableAbilityChargesOnTalentUpgrade(self.0, hAbility.0, pszTalentName.as_ptr(), pszTalentName.len()) } }
    /// VScript: `CDOTABaseAbility:EndChannel` (`server`)
    pub fn end_channel(self, bInterrupted: bool) { unsafe { raw::dota_m_CDOTABaseAbility_EndChannel(self.0, if bInterrupted { 1 } else { 0 }) } }
    /// Clear the cooldown remaining on this ability.
    ///
    /// VScript: `CDOTABaseAbility:EndCooldown` (`server`)
    pub fn end_cooldown(self) { unsafe { raw::dota_m_CDOTABaseAbility_EndCooldown(self.0) } }
    /// VScript: `CDOTABaseAbility:ForceSetFrozenCooldown` (`server`)
    pub fn force_set_frozen_cooldown(self, nValue: i32) { unsafe { raw::dota_m_CDOTABaseAbility_ForceSetFrozenCooldown(self.0, nValue) } }
    /// VScript: `CDOTABaseAbility:GetAOERadius` (`server`)
    pub fn get_aoe_radius(self) -> f32 { unsafe { raw::dota_m_CDOTABaseAbility_GetAOERadius(self.0) } }
    /// VScript: `CDOTABaseAbility:GetAbilityChargeRestoreTime` (`server`)
    pub fn get_ability_charge_restore_time(self, iLevel: i32) -> f32 { unsafe { raw::dota_m_CDOTABaseAbility_GetAbilityChargeRestoreTime(self.0, iLevel) } }
    /// VScript: `CDOTABaseAbility:GetAbilityDamage` (`server`)
    pub fn get_ability_damage(self) -> i32 { unsafe { raw::dota_m_CDOTABaseAbility_GetAbilityDamage(self.0) } }
    /// VScript: `CDOTABaseAbility:GetAbilityIndex` (`server`)
    pub fn get_ability_index(self) -> i32 { unsafe { raw::dota_m_CDOTABaseAbility_GetAbilityIndex(self.0) } }
    /// VScript: `CDOTABaseAbility:GetAbilityTargetFlags` (`server`)
    pub fn get_ability_target_flags(self) -> i32 { unsafe { raw::dota_m_CDOTABaseAbility_GetAbilityTargetFlags(self.0) } }
    /// VScript: `CDOTABaseAbility:GetAbilityTargetTeam` (`server`)
    pub fn get_ability_target_team(self) -> i32 { unsafe { raw::dota_m_CDOTABaseAbility_GetAbilityTargetTeam(self.0) } }
    /// VScript: `CDOTABaseAbility:GetAbilityTargetType` (`server`)
    pub fn get_ability_target_type(self) -> i32 { unsafe { raw::dota_m_CDOTABaseAbility_GetAbilityTargetType(self.0) } }
    /// VScript: `CDOTABaseAbility:GetAbilityType` (`server`)
    pub fn get_ability_type(self) -> i32 { unsafe { raw::dota_m_CDOTABaseAbility_GetAbilityType(self.0) } }
    /// Gets the current Alt Cast State.
    ///
    /// VScript: `CDOTABaseAbility:GetAltCastState` (`server`)
    pub fn get_alt_cast_state(self) -> bool { unsafe { raw::dota_m_CDOTABaseAbility_GetAltCastState(self.0) != 0 } }
    /// VScript: `CDOTABaseAbility:GetAnimationIgnoresModelScale` (`server`)
    pub fn get_animation_ignores_model_scale(self) -> bool { unsafe { raw::dota_m_CDOTABaseAbility_GetAnimationIgnoresModelScale(self.0) != 0 } }
    /// VScript: `CDOTABaseAbility:GetAutoCastState` (`server`)
    pub fn get_auto_cast_state(self) -> bool { unsafe { raw::dota_m_CDOTABaseAbility_GetAutoCastState(self.0) != 0 } }
    /// VScript: `CDOTABaseAbility:GetBackswingTime` (`server`)
    pub fn get_backswing_time(self) -> f32 { unsafe { raw::dota_m_CDOTABaseAbility_GetBackswingTime(self.0) } }
    /// VScript: `CDOTABaseAbility:GetBehavior` (`both`)
    pub fn get_behavior(self) -> f32 { unsafe { raw::dota_m_CDOTABaseAbility_GetBehavior(self.0) } }
    /// Get ability behavior flags as an int for compatability.
    ///
    /// VScript: `CDOTABaseAbility:GetBehaviorInt` (`both`)
    pub fn get_behavior_int(self) -> i32 { unsafe { raw::dota_m_CDOTABaseAbility_GetBehaviorInt(self.0) } }
    /// VScript: `CDOTABaseAbility:GetCastPointModifier` (`both`)
    pub fn get_cast_point_modifier(self) -> f32 { unsafe { raw::dota_m_CDOTABaseAbility_GetCastPointModifier(self.0) } }
    /// Gets the cast range of the ability.
    ///
    /// VScript: `CDOTABaseAbility:GetCastRange` (`server`)
    pub fn get_cast_range(self, vLocation: Vec3, hTarget: Entity) -> i32 { unsafe { raw::dota_m_CDOTABaseAbility_GetCastRange(self.0, vLocation.x, vLocation.y, vLocation.z, hTarget.0) } }
    /// Get the owner of this ability.
    ///
    /// VScript: `CDOTABaseAbility:GetCaster` (`both`)
    pub fn get_caster(self) -> Entity { Entity(unsafe { raw::dota_m_CDOTABaseAbility_GetCaster(self.0) }) }
    /// VScript: `CDOTABaseAbility:GetChannelStartTime` (`server`)
    pub fn get_channel_start_time(self) -> f32 { unsafe { raw::dota_m_CDOTABaseAbility_GetChannelStartTime(self.0) } }
    /// VScript: `CDOTABaseAbility:GetChannelTime` (`server`)
    pub fn get_channel_time(self) -> f32 { unsafe { raw::dota_m_CDOTABaseAbility_GetChannelTime(self.0) } }
    /// VScript: `CDOTABaseAbility:GetChannelledHealthCostPerSecond` (`server`)
    pub fn get_channelled_health_cost_per_second(self, iLevel: i32) -> i32 { unsafe { raw::dota_m_CDOTABaseAbility_GetChannelledHealthCostPerSecond(self.0, iLevel) } }
    /// VScript: `CDOTABaseAbility:GetChannelledManaCostPerSecond` (`server`)
    pub fn get_channelled_mana_cost_per_second(self, iLevel: i32) -> i32 { unsafe { raw::dota_m_CDOTABaseAbility_GetChannelledManaCostPerSecond(self.0, iLevel) } }
    /// VScript: `CDOTABaseAbility:GetConceptRecipientType` (`server`)
    pub fn get_concept_recipient_type(self) -> i32 { unsafe { raw::dota_m_CDOTABaseAbility_GetConceptRecipientType(self.0) } }
    /// Get the cooldown duration for this ability at a given level, not the amount of cooldown actually left.
    ///
    /// VScript: `CDOTABaseAbility:GetCooldown` (`server`)
    pub fn get_cooldown(self, iLevel: i32) -> f32 { unsafe { raw::dota_m_CDOTABaseAbility_GetCooldown(self.0, iLevel) } }
    /// VScript: `CDOTABaseAbility:GetCooldownTime` (`server`)
    pub fn get_cooldown_time(self) -> f32 { unsafe { raw::dota_m_CDOTABaseAbility_GetCooldownTime(self.0) } }
    /// VScript: `CDOTABaseAbility:GetCooldownTimeRemaining` (`server`)
    pub fn get_cooldown_time_remaining(self) -> f32 { unsafe { raw::dota_m_CDOTABaseAbility_GetCooldownTimeRemaining(self.0) } }
    /// The number of charges remaining on this ability.
    ///
    /// VScript: `CDOTABaseAbility:GetCurrentAbilityCharges` (`both`)
    pub fn get_current_ability_charges(self) -> i32 { unsafe { raw::dota_m_CDOTABaseAbility_GetCurrentAbilityCharges(self.0) } }
    /// VScript: `CDOTABaseAbility:GetCursorTarget` (`server`)
    pub fn get_cursor_target(self) -> Entity { Entity(unsafe { raw::dota_m_CDOTABaseAbility_GetCursorTarget(self.0) }) }
    /// VScript: `CDOTABaseAbility:GetDuration` (`server`)
    pub fn get_duration(self) -> f32 { unsafe { raw::dota_m_CDOTABaseAbility_GetDuration(self.0) } }
    /// Gets the cast range of the ability, taking modifiers into account.
    ///
    /// VScript: `CDOTABaseAbility:GetEffectiveCastRange` (`server`)
    pub fn get_effective_cast_range(self, vLocation: Vec3, hTarget: Entity) -> i32 { unsafe { raw::dota_m_CDOTABaseAbility_GetEffectiveCastRange(self.0, vLocation.x, vLocation.y, vLocation.z, hTarget.0) } }
    /// VScript: `CDOTABaseAbility:GetEffectiveCooldown` (`server`)
    pub fn get_effective_cooldown(self, iLevel: i32) -> f32 { unsafe { raw::dota_m_CDOTABaseAbility_GetEffectiveCooldown(self.0, iLevel) } }
    /// VScript: `CDOTABaseAbility:GetEffectiveHealthCost` (`server`)
    pub fn get_effective_health_cost(self, iLevel: i32) -> i32 { unsafe { raw::dota_m_CDOTABaseAbility_GetEffectiveHealthCost(self.0, iLevel) } }
    /// VScript: `CDOTABaseAbility:GetEffectiveManaCost` (`server`)
    pub fn get_effective_mana_cost(self, iLevel: i32) -> i32 { unsafe { raw::dota_m_CDOTABaseAbility_GetEffectiveManaCost(self.0, iLevel) } }
    /// VScript: `CDOTABaseAbility:GetGoldCost` (`server`)
    pub fn get_gold_cost(self, iLevel: i32) -> i32 { unsafe { raw::dota_m_CDOTABaseAbility_GetGoldCost(self.0, iLevel) } }
    /// VScript: `CDOTABaseAbility:GetGoldCostForUpgrade` (`server`)
    pub fn get_gold_cost_for_upgrade(self, iLevel: i32) -> i32 { unsafe { raw::dota_m_CDOTABaseAbility_GetGoldCostForUpgrade(self.0, iLevel) } }
    /// VScript: `CDOTABaseAbility:GetHealthCost` (`server`)
    pub fn get_health_cost(self, iLevel: i32) -> i32 { unsafe { raw::dota_m_CDOTABaseAbility_GetHealthCost(self.0, iLevel) } }
    /// VScript: `CDOTABaseAbility:GetHeroLevelRequiredToUpgrade` (`server`)
    pub fn get_hero_level_required_to_upgrade(self) -> i32 { unsafe { raw::dota_m_CDOTABaseAbility_GetHeroLevelRequiredToUpgrade(self.0) } }
    /// VScript: `CDOTABaseAbility:GetInitialAbilityCharges` (`server`)
    pub fn get_initial_ability_charges(self, iLevel: i32) -> i32 { unsafe { raw::dota_m_CDOTABaseAbility_GetInitialAbilityCharges(self.0, iLevel) } }
    /// VScript: `CDOTABaseAbility:GetManaCost` (`server`)
    pub fn get_mana_cost(self, iLevel: i32) -> i32 { unsafe { raw::dota_m_CDOTABaseAbility_GetManaCost(self.0, iLevel) } }
    /// VScript: `CDOTABaseAbility:GetMaxAbilityCharges` (`server`)
    pub fn get_max_ability_charges(self, iLevel: i32) -> i32 { unsafe { raw::dota_m_CDOTABaseAbility_GetMaxAbilityCharges(self.0, iLevel) } }
    /// VScript: `CDOTABaseAbility:GetMaxLevel` (`server`)
    pub fn get_max_level(self) -> i32 { unsafe { raw::dota_m_CDOTABaseAbility_GetMaxLevel(self.0) } }
    /// VScript: `CDOTABaseAbility:GetModifierValue` (`server`)
    pub fn get_modifier_value(self) -> f32 { unsafe { raw::dota_m_CDOTABaseAbility_GetModifierValue(self.0) } }
    /// VScript: `CDOTABaseAbility:GetModifierValueBonus` (`server`)
    pub fn get_modifier_value_bonus(self) -> f32 { unsafe { raw::dota_m_CDOTABaseAbility_GetModifierValueBonus(self.0) } }
    /// VScript: `CDOTABaseAbility:GetPlaybackRateOverride` (`server`)
    pub fn get_playback_rate_override(self) -> f32 { unsafe { raw::dota_m_CDOTABaseAbility_GetPlaybackRateOverride(self.0) } }
    /// Whether or not this ability is toggled.
    ///
    /// VScript: `CDOTABaseAbility:GetToggleState` (`both`)
    pub fn get_toggle_state(self) -> bool { unsafe { raw::dota_m_CDOTABaseAbility_GetToggleState(self.0) != 0 } }
    /// VScript: `CDOTABaseAbility:GetUpgradeRecommended` (`server`)
    pub fn get_upgrade_recommended(self) -> bool { unsafe { raw::dota_m_CDOTABaseAbility_GetUpgradeRecommended(self.0) != 0 } }
    /// VScript: `CDOTABaseAbility:HeroXPChange` (`server`)
    pub fn hero_xp_change(self, flXP: f32) -> bool { unsafe { raw::dota_m_CDOTABaseAbility_HeroXPChange(self.0, flXP) != 0 } }
    /// VScript: `CDOTABaseAbility:IncrementModifierRefCount` (`server`)
    pub fn increment_modifier_ref_count(self) { unsafe { raw::dota_m_CDOTABaseAbility_IncrementModifierRefCount(self.0) } }
    /// VScript: `CDOTABaseAbility:IsActivated` (`server`)
    pub fn is_activated(self) -> bool { unsafe { raw::dota_m_CDOTABaseAbility_IsActivated(self.0) != 0 } }
    /// VScript: `CDOTABaseAbility:IsAttributeBonus` (`server`)
    pub fn is_attribute_bonus(self) -> bool { unsafe { raw::dota_m_CDOTABaseAbility_IsAttributeBonus(self.0) != 0 } }
    /// VScript: `CDOTABaseAbility:IsCooldownReady` (`server`)
    pub fn is_cooldown_ready(self) -> bool { unsafe { raw::dota_m_CDOTABaseAbility_IsCooldownReady(self.0) != 0 } }
    /// VScript: `CDOTABaseAbility:IsCosmetic` (`server`)
    pub fn is_cosmetic(self, hEntity: Entity) -> bool { unsafe { raw::dota_m_CDOTABaseAbility_IsCosmetic(self.0, hEntity.0) != 0 } }
    /// Returns whether the ability can be cast.
    ///
    /// VScript: `CDOTABaseAbility:IsFullyCastable` (`server`)
    pub fn is_fully_castable(self) -> bool { unsafe { raw::dota_m_CDOTABaseAbility_IsFullyCastable(self.0) != 0 } }
    /// VScript: `CDOTABaseAbility:IsHidden` (`server`)
    pub fn is_hidden(self) -> bool { unsafe { raw::dota_m_CDOTABaseAbility_IsHidden(self.0) != 0 } }
    /// VScript: `CDOTABaseAbility:IsHiddenAsSecondaryAbility` (`server`)
    pub fn is_hidden_as_secondary_ability(self) -> bool { unsafe { raw::dota_m_CDOTABaseAbility_IsHiddenAsSecondaryAbility(self.0) != 0 } }
    /// VScript: `CDOTABaseAbility:IsHiddenWhenStolen` (`server`)
    pub fn is_hidden_when_stolen(self) -> bool { unsafe { raw::dota_m_CDOTABaseAbility_IsHiddenWhenStolen(self.0) != 0 } }
    /// Returns whether the ability is currently casting.
    ///
    /// VScript: `CDOTABaseAbility:IsInAbilityPhase` (`server`)
    pub fn is_in_ability_phase(self) -> bool { unsafe { raw::dota_m_CDOTABaseAbility_IsInAbilityPhase(self.0) != 0 } }
    /// Whether or not this ability is an item.
    ///
    /// VScript: `CDOTABaseAbility:IsItem` (`both`)
    pub fn is_item(self) -> bool { unsafe { raw::dota_m_CDOTABaseAbility_IsItem(self.0) != 0 } }
    /// VScript: `CDOTABaseAbility:IsOwnersGoldEnough` (`server`)
    pub fn is_owners_gold_enough(self, nIssuerPlayerID: i32) -> bool { unsafe { raw::dota_m_CDOTABaseAbility_IsOwnersGoldEnough(self.0, nIssuerPlayerID) != 0 } }
    /// VScript: `CDOTABaseAbility:IsOwnersGoldEnoughForUpgrade` (`server`)
    pub fn is_owners_gold_enough_for_upgrade(self) -> bool { unsafe { raw::dota_m_CDOTABaseAbility_IsOwnersGoldEnoughForUpgrade(self.0) != 0 } }
    /// VScript: `CDOTABaseAbility:IsOwnersManaEnough` (`server`)
    pub fn is_owners_mana_enough(self) -> bool { unsafe { raw::dota_m_CDOTABaseAbility_IsOwnersManaEnough(self.0) != 0 } }
    /// VScript: `CDOTABaseAbility:IsPassive` (`server`)
    pub fn is_passive(self) -> bool { unsafe { raw::dota_m_CDOTABaseAbility_IsPassive(self.0) != 0 } }
    /// VScript: `CDOTABaseAbility:IsRefreshable` (`server`)
    pub fn is_refreshable(self) -> bool { unsafe { raw::dota_m_CDOTABaseAbility_IsRefreshable(self.0) != 0 } }
    /// VScript: `CDOTABaseAbility:IsSharedWithTeammates` (`server`)
    pub fn is_shared_with_teammates(self) -> bool { unsafe { raw::dota_m_CDOTABaseAbility_IsSharedWithTeammates(self.0) != 0 } }
    /// VScript: `CDOTABaseAbility:IsStealable` (`server`)
    pub fn is_stealable(self) -> bool { unsafe { raw::dota_m_CDOTABaseAbility_IsStealable(self.0) != 0 } }
    /// VScript: `CDOTABaseAbility:IsStolen` (`server`)
    pub fn is_stolen(self) -> bool { unsafe { raw::dota_m_CDOTABaseAbility_IsStolen(self.0) != 0 } }
    /// VScript: `CDOTABaseAbility:IsToggle` (`server`)
    pub fn is_toggle(self) -> bool { unsafe { raw::dota_m_CDOTABaseAbility_IsToggle(self.0) != 0 } }
    /// VScript: `CDOTABaseAbility:IsTrained` (`server`)
    pub fn is_trained(self) -> bool { unsafe { raw::dota_m_CDOTABaseAbility_IsTrained(self.0) != 0 } }
    /// Mark the ability button for this ability as needing a refresh.
    ///
    /// VScript: `CDOTABaseAbility:MarkAbilityButtonDirty` (`server`)
    pub fn mark_ability_button_dirty(self) { unsafe { raw::dota_m_CDOTABaseAbility_MarkAbilityButtonDirty(self.0) } }
    /// VScript: `CDOTABaseAbility:NumModifiersUsingAbility` (`server`)
    pub fn num_modifiers_using_ability(self) -> i32 { unsafe { raw::dota_m_CDOTABaseAbility_NumModifiersUsingAbility(self.0) } }
    /// VScript: `CDOTABaseAbility:OnAbilityPhaseInterrupted` (`server`)
    pub fn on_ability_phase_interrupted(self) { unsafe { raw::dota_m_CDOTABaseAbility_OnAbilityPhaseInterrupted(self.0) } }
    /// VScript: `CDOTABaseAbility:OnAbilityPhaseStart` (`server`)
    pub fn on_ability_phase_start(self) -> bool { unsafe { raw::dota_m_CDOTABaseAbility_OnAbilityPhaseStart(self.0) != 0 } }
    /// VScript: `CDOTABaseAbility:OnAbilityPinged` (`server`)
    pub fn on_ability_pinged(self, nPlayerID: i32, bCtrlHeld: bool) { unsafe { raw::dota_m_CDOTABaseAbility_OnAbilityPinged(self.0, nPlayerID, if bCtrlHeld { 1 } else { 0 }) } }
    /// VScript: `CDOTABaseAbility:OnChannelFinish` (`server`)
    pub fn on_channel_finish(self, bInterrupted: bool) { unsafe { raw::dota_m_CDOTABaseAbility_OnChannelFinish(self.0, if bInterrupted { 1 } else { 0 }) } }
    /// VScript: `CDOTABaseAbility:OnChannelThink` (`server`)
    pub fn on_channel_think(self, flInterval: f32) { unsafe { raw::dota_m_CDOTABaseAbility_OnChannelThink(self.0, flInterval) } }
    /// VScript: `CDOTABaseAbility:OnHeroCalculateStatBonus` (`server`)
    pub fn on_hero_calculate_stat_bonus(self) { unsafe { raw::dota_m_CDOTABaseAbility_OnHeroCalculateStatBonus(self.0) } }
    /// VScript: `CDOTABaseAbility:OnHeroLevelUp` (`server`)
    pub fn on_hero_level_up(self) { unsafe { raw::dota_m_CDOTABaseAbility_OnHeroLevelUp(self.0) } }
    /// VScript: `CDOTABaseAbility:OnOwnerDied` (`server`)
    pub fn on_owner_died(self) { unsafe { raw::dota_m_CDOTABaseAbility_OnOwnerDied(self.0) } }
    /// VScript: `CDOTABaseAbility:OnOwnerSpawned` (`server`)
    pub fn on_owner_spawned(self) { unsafe { raw::dota_m_CDOTABaseAbility_OnOwnerSpawned(self.0) } }
    /// VScript: `CDOTABaseAbility:OnSpellStart` (`server`)
    pub fn on_spell_start(self) { unsafe { raw::dota_m_CDOTABaseAbility_OnSpellStart(self.0) } }
    /// VScript: `CDOTABaseAbility:OnToggle` (`server`)
    pub fn on_toggle(self) { unsafe { raw::dota_m_CDOTABaseAbility_OnToggle(self.0) } }
    /// VScript: `CDOTABaseAbility:OnUpgrade` (`server`)
    pub fn on_upgrade(self) { unsafe { raw::dota_m_CDOTABaseAbility_OnUpgrade(self.0) } }
    /// VScript: `CDOTABaseAbility:PayGoldCost` (`server`)
    pub fn pay_gold_cost(self) { unsafe { raw::dota_m_CDOTABaseAbility_PayGoldCost(self.0) } }
    /// VScript: `CDOTABaseAbility:PayGoldCostForUpgrade` (`server`)
    pub fn pay_gold_cost_for_upgrade(self) { unsafe { raw::dota_m_CDOTABaseAbility_PayGoldCostForUpgrade(self.0) } }
    /// VScript: `CDOTABaseAbility:PayHealthCost` (`server`)
    pub fn pay_health_cost(self) { unsafe { raw::dota_m_CDOTABaseAbility_PayHealthCost(self.0) } }
    /// VScript: `CDOTABaseAbility:PayManaCost` (`server`)
    pub fn pay_mana_cost(self) { unsafe { raw::dota_m_CDOTABaseAbility_PayManaCost(self.0) } }
    /// VScript: `CDOTABaseAbility:PlaysDefaultAnimWhenStolen` (`server`)
    pub fn plays_default_anim_when_stolen(self) -> bool { unsafe { raw::dota_m_CDOTABaseAbility_PlaysDefaultAnimWhenStolen(self.0) != 0 } }
    /// VScript: `CDOTABaseAbility:ProcsMagicStick` (`server`)
    pub fn procs_magic_stick(self) -> bool { unsafe { raw::dota_m_CDOTABaseAbility_ProcsMagicStick(self.0) != 0 } }
    /// VScript: `CDOTABaseAbility:RefCountsModifiers` (`server`)
    pub fn ref_counts_modifiers(self) -> bool { unsafe { raw::dota_m_CDOTABaseAbility_RefCountsModifiers(self.0) != 0 } }
    /// VScript: `CDOTABaseAbility:RefreshAbilityValues`
    pub fn refresh_ability_values(self) { unsafe { raw::dota_m_CDOTABaseAbility_RefreshAbilityValues(self.0) } }
    /// VScript: `CDOTABaseAbility:RefreshCharges` (`server`)
    pub fn refresh_charges(self) { unsafe { raw::dota_m_CDOTABaseAbility_RefreshCharges(self.0) } }
    /// VScript: `CDOTABaseAbility:RefreshIntrinsicModifier` (`server`)
    pub fn refresh_intrinsic_modifier(self) { unsafe { raw::dota_m_CDOTABaseAbility_RefreshIntrinsicModifier(self.0) } }
    /// VScript: `CDOTABaseAbility:RefundHealthCost` (`server`)
    pub fn refund_health_cost(self) { unsafe { raw::dota_m_CDOTABaseAbility_RefundHealthCost(self.0) } }
    /// VScript: `CDOTABaseAbility:RefundManaCost` (`server`)
    pub fn refund_mana_cost(self) { unsafe { raw::dota_m_CDOTABaseAbility_RefundManaCost(self.0) } }
    /// VScript: `CDOTABaseAbility:RequiresFacing` (`server`)
    pub fn requires_facing(self) -> bool { unsafe { raw::dota_m_CDOTABaseAbility_RequiresFacing(self.0) != 0 } }
    /// VScript: `CDOTABaseAbility:ResetToggleOnRespawn` (`server`)
    pub fn reset_toggle_on_respawn(self) -> bool { unsafe { raw::dota_m_CDOTABaseAbility_ResetToggleOnRespawn(self.0) != 0 } }
    /// VScript: `CDOTABaseAbility:SetAbilityIndex` (`server`)
    pub fn set_ability_index(self, iIndex: i32) { unsafe { raw::dota_m_CDOTABaseAbility_SetAbilityIndex(self.0, iIndex) } }
    /// VScript: `CDOTABaseAbility:SetActivated` (`server`)
    pub fn set_activated(self, bActivated: bool) { unsafe { raw::dota_m_CDOTABaseAbility_SetActivated(self.0, if bActivated { 1 } else { 0 }) } }
    /// Set Alt Cast State to a specific value (true for on, false for off).
    ///
    /// VScript: `CDOTABaseAbility:SetAltCastState` (`server`)
    pub fn set_alt_cast_state(self, bAltCastEnabled: bool) { unsafe { raw::dota_m_CDOTABaseAbility_SetAltCastState(self.0, if bAltCastEnabled { 1 } else { 0 }) } }
    /// VScript: `CDOTABaseAbility:SetChanneling` (`server`)
    pub fn set_channeling(self, bChanneling: bool) { unsafe { raw::dota_m_CDOTABaseAbility_SetChanneling(self.0, if bChanneling { 1 } else { 0 }) } }
    /// VScript: `CDOTABaseAbility:SetCurrentAbilityCharges` (`server`)
    pub fn set_current_ability_charges(self, nCharges: i32) { unsafe { raw::dota_m_CDOTABaseAbility_SetCurrentAbilityCharges(self.0, nCharges) } }
    /// VScript: `CDOTABaseAbility:SetFrozenCooldown` (`server`)
    pub fn set_frozen_cooldown(self, bFrozenCooldown: bool) { unsafe { raw::dota_m_CDOTABaseAbility_SetFrozenCooldown(self.0, if bFrozenCooldown { 1 } else { 0 }) } }
    /// VScript: `CDOTABaseAbility:SetHidden` (`server`)
    pub fn set_hidden(self, bHidden: bool) { unsafe { raw::dota_m_CDOTABaseAbility_SetHidden(self.0, if bHidden { 1 } else { 0 }) } }
    /// VScript: `CDOTABaseAbility:SetInAbilityPhase` (`server`)
    pub fn set_in_ability_phase(self, bInAbilityPhase: bool) { unsafe { raw::dota_m_CDOTABaseAbility_SetInAbilityPhase(self.0, if bInAbilityPhase { 1 } else { 0 }) } }
    /// Sets the level of this ability.
    ///
    /// VScript: `CDOTABaseAbility:SetLevel` (`server`)
    pub fn set_level(self, iLevel: i32) { unsafe { raw::dota_m_CDOTABaseAbility_SetLevel(self.0, iLevel) } }
    /// VScript: `CDOTABaseAbility:SetOverrideCastPoint` (`server`)
    pub fn set_override_cast_point(self, flCastPoint: f32) { unsafe { raw::dota_m_CDOTABaseAbility_SetOverrideCastPoint(self.0, flCastPoint) } }
    /// VScript: `CDOTABaseAbility:SetRefCountsModifiers` (`server`)
    pub fn set_ref_counts_modifiers(self, bRefCounts: bool) { unsafe { raw::dota_m_CDOTABaseAbility_SetRefCountsModifiers(self.0, if bRefCounts { 1 } else { 0 }) } }
    /// VScript: `CDOTABaseAbility:SetStealable` (`server`)
    pub fn set_stealable(self, bStealable: bool) { unsafe { raw::dota_m_CDOTABaseAbility_SetStealable(self.0, if bStealable { 1 } else { 0 }) } }
    /// VScript: `CDOTABaseAbility:SetStolen` (`server`)
    pub fn set_stolen(self, bStolen: bool) { unsafe { raw::dota_m_CDOTABaseAbility_SetStolen(self.0, if bStolen { 1 } else { 0 }) } }
    /// VScript: `CDOTABaseAbility:SetUpgradeRecommended` (`server`)
    pub fn set_upgrade_recommended(self, bUpgradeRecommended: bool) { unsafe { raw::dota_m_CDOTABaseAbility_SetUpgradeRecommended(self.0, if bUpgradeRecommended { 1 } else { 0 }) } }
    /// This is what the Alt Cast State of the ability was when it was initially cast. Updated during Execute Orders.
    ///
    /// VScript: `CDOTABaseAbility:ShouldAltCast` (`server`)
    pub fn should_alt_cast(self) -> bool { unsafe { raw::dota_m_CDOTABaseAbility_ShouldAltCast(self.0) != 0 } }
    /// VScript: `CDOTABaseAbility:ShouldUseResources` (`server`)
    pub fn should_use_resources(self) -> bool { unsafe { raw::dota_m_CDOTABaseAbility_ShouldUseResources(self.0) != 0 } }
    /// VScript: `CDOTABaseAbility:SpeakAbilityConcept` (`server`)
    pub fn speak_ability_concept(self, iConcept: i32) { unsafe { raw::dota_m_CDOTABaseAbility_SpeakAbilityConcept(self.0, iConcept) } }
    /// VScript: `CDOTABaseAbility:StartCooldown` (`server`)
    pub fn start_cooldown(self, flCooldown: f32) { unsafe { raw::dota_m_CDOTABaseAbility_StartCooldown(self.0, flCooldown) } }
    /// VScript: `CDOTABaseAbility:ToggleAbility` (`server`)
    pub fn toggle_ability(self) { unsafe { raw::dota_m_CDOTABaseAbility_ToggleAbility(self.0) } }
    /// Toggle the Alt Cast State of an Ability.
    ///
    /// VScript: `CDOTABaseAbility:ToggleAltCast` (`server`)
    pub fn toggle_alt_cast(self) { unsafe { raw::dota_m_CDOTABaseAbility_ToggleAltCast(self.0) } }
    /// VScript: `CDOTABaseAbility:ToggleAutoCast` (`server`)
    pub fn toggle_auto_cast(self) { unsafe { raw::dota_m_CDOTABaseAbility_ToggleAutoCast(self.0) } }
    /// VScript: `CDOTABaseAbility:UseResources` (`server`)
    pub fn use_resources(self, bMana: bool, bUseHealth: bool, bGold: bool, bCooldown: bool) { unsafe { raw::dota_m_CDOTABaseAbility_UseResources(self.0, if bMana { 1 } else { 0 }, if bUseHealth { 1 } else { 0 }, if bGold { 1 } else { 0 }, if bCooldown { 1 } else { 0 }) } }
    /// Const char* pszAbilityName.
    ///
    /// VScript: `CDOTABaseGameMode:AddAbilityUpgradeToWhitelist` (`server`)
    pub fn add_ability_upgrade_to_whitelist(self, pszAbilityName: &str) { unsafe { raw::dota_m_CDOTABaseGameMode_AddAbilityUpgradeToWhitelist(self.0, pszAbilityName.as_ptr(), pszAbilityName.len()) } }
    /// Add an item to purchase at a custom shop.
    ///
    /// VScript: `CDOTABaseGameMode:AddItemToCustomShop` (`server`)
    pub fn add_item_to_custom_shop(self, pszItemName: &str, pszShopName: &str, pszCategory: &str) { unsafe { raw::dota_m_CDOTABaseGameMode_AddItemToCustomShop(self.0, pszItemName.as_ptr(), pszItemName.len(), pszShopName.as_ptr(), pszShopName.len(), pszCategory.as_ptr(), pszCategory.len()) } }
    /// Begin tracking a sequence of events using the real time combat analyzer.
    ///
    /// VScript: `CDOTABaseGameMode:AddRealTimeCombatAnalyzerQuery` (`server`)
    pub fn add_real_time_combat_analyzer_query(self, hQueryTable: Entity, hPlayer: Entity, pszQueryName: &str) -> i32 { unsafe { raw::dota_m_CDOTABaseGameMode_AddRealTimeCombatAnalyzerQuery(self.0, hQueryTable.0, hPlayer.0, pszQueryName.as_ptr(), pszQueryName.len()) } }
    /// Allocates an entity which can be used by custom games to control FoW occlusion volumes.
    ///
    /// VScript: `CDOTABaseGameMode:AllocateFowBlockerRegion` (`server`)
    pub fn allocate_fow_blocker_region(self, flMinX: f32, flMinY: f32, flMaxX: f32, flMaxY: f32, flGridSize: f32) -> Entity { Entity(unsafe { raw::dota_m_CDOTABaseGameMode_AllocateFowBlockerRegion(self.0, flMinX, flMinY, flMaxX, flMaxY, flGridSize) }) }
    /// Get if weather effects are disabled on the client.
    ///
    /// VScript: `CDOTABaseGameMode:AreWeatherEffectsDisabled` (`server`)
    pub fn are_weather_effects_disabled(self) -> bool { unsafe { raw::dota_m_CDOTABaseGameMode_AreWeatherEffectsDisabled(self.0) != 0 } }
    /// Clear the script filter that controls bounty rune pickup behavior.
    ///
    /// VScript: `CDOTABaseGameMode:ClearBountyRunePickupFilter` (`server`)
    pub fn clear_bounty_rune_pickup_filter(self) { unsafe { raw::dota_m_CDOTABaseGameMode_ClearBountyRunePickupFilter(self.0) } }
    /// Clear the script filter that controls how a unit takes damage.
    ///
    /// VScript: `CDOTABaseGameMode:ClearDamageFilter` (`server`)
    pub fn clear_damage_filter(self) { unsafe { raw::dota_m_CDOTABaseGameMode_ClearDamageFilter(self.0) } }
    /// Clear the script filter that controls when a unit picks up an item.
    ///
    /// VScript: `CDOTABaseGameMode:ClearExecuteOrderFilter` (`server`)
    pub fn clear_execute_order_filter(self) { unsafe { raw::dota_m_CDOTABaseGameMode_ClearExecuteOrderFilter(self.0) } }
    /// Clear the script filter that controls how a unit heals.
    ///
    /// VScript: `CDOTABaseGameMode:ClearHealingFilter` (`server`)
    pub fn clear_healing_filter(self) { unsafe { raw::dota_m_CDOTABaseGameMode_ClearHealingFilter(self.0) } }
    /// Clear the script filter that controls the item added to inventory filter.
    ///
    /// VScript: `CDOTABaseGameMode:ClearItemAddedToInventoryFilter` (`server`)
    pub fn clear_item_added_to_inventory_filter(self) { unsafe { raw::dota_m_CDOTABaseGameMode_ClearItemAddedToInventoryFilter(self.0) } }
    /// Clear the script filter that controls the modifier filter.
    ///
    /// VScript: `CDOTABaseGameMode:ClearModifierGainedFilter` (`server`)
    pub fn clear_modifier_gained_filter(self) { unsafe { raw::dota_m_CDOTABaseGameMode_ClearModifierGainedFilter(self.0) } }
    /// Clear the script filter that controls how hero experience is modified.
    ///
    /// VScript: `CDOTABaseGameMode:ClearModifyExperienceFilter` (`server`)
    pub fn clear_modify_experience_filter(self) { unsafe { raw::dota_m_CDOTABaseGameMode_ClearModifyExperienceFilter(self.0) } }
    /// Clear the script filter that controls how hero gold is modified.
    ///
    /// VScript: `CDOTABaseGameMode:ClearModifyGoldFilter` (`server`)
    pub fn clear_modify_gold_filter(self) { unsafe { raw::dota_m_CDOTABaseGameMode_ClearModifyGoldFilter(self.0) } }
    /// Clear the script filter that controls what rune spawns.
    ///
    /// VScript: `CDOTABaseGameMode:ClearRuneSpawnFilter` (`server`)
    pub fn clear_rune_spawn_filter(self) { unsafe { raw::dota_m_CDOTABaseGameMode_ClearRuneSpawnFilter(self.0) } }
    /// Clear the script filter that controls when tracking projectiles are launched.
    ///
    /// VScript: `CDOTABaseGameMode:ClearTrackingProjectileFilter` (`server`)
    pub fn clear_tracking_projectile_filter(self) { unsafe { raw::dota_m_CDOTABaseGameMode_ClearTrackingProjectileFilter(self.0) } }
    /// Disable npc_dota_creature clumping behavior by default.
    ///
    /// VScript: `CDOTABaseGameMode:DisableClumpingBehaviorByDefault` (`server`)
    pub fn disable_clumping_behavior_by_default(self, bDisabled: bool) { unsafe { raw::dota_m_CDOTABaseGameMode_DisableClumpingBehaviorByDefault(self.0, if bDisabled { 1 } else { 0 }) } }
    /// Use to disable hud flip for this mod.
    ///
    /// VScript: `CDOTABaseGameMode:DisableHudFlip` (`server`)
    pub fn disable_hud_flip(self, bDisable: bool) { unsafe { raw::dota_m_CDOTABaseGameMode_DisableHudFlip(self.0, if bDisable { 1 } else { 0 }) } }
    /// Bool bEnabled.
    ///
    /// VScript: `CDOTABaseGameMode:EnableAbilityUpgradeWhitelist` (`server`)
    pub fn enable_ability_upgrade_whitelist(self, bEnabled: bool) { unsafe { raw::dota_m_CDOTABaseGameMode_EnableAbilityUpgradeWhitelist(self.0, if bEnabled { 1 } else { 0 }) } }
    /// Show the player hero's inventory in the HUD, regardless of what unit is selected.
    ///
    /// VScript: `CDOTABaseGameMode:GetAlwaysShowPlayerInventory` (`server`)
    pub fn get_always_show_player_inventory(self) -> bool { unsafe { raw::dota_m_CDOTABaseGameMode_GetAlwaysShowPlayerInventory(self.0) != 0 } }
    /// Get whether player names are always shown, regardless of client setting.
    ///
    /// VScript: `CDOTABaseGameMode:GetAlwaysShowPlayerNames` (`server`)
    pub fn get_always_show_player_names(self) -> bool { unsafe { raw::dota_m_CDOTABaseGameMode_GetAlwaysShowPlayerNames(self.0) != 0 } }
    /// Are in-game announcers disabled?
    ///
    /// VScript: `CDOTABaseGameMode:GetAnnouncerDisabled` (`server`)
    pub fn get_announcer_disabled(self) -> bool { unsafe { raw::dota_m_CDOTABaseGameMode_GetAnnouncerDisabled(self.0) != 0 } }
    /// Is the announcer announcing the mode / saying Choose Your Hero on start of custom games disabled?
    ///
    /// VScript: `CDOTABaseGameMode:GetAnnouncerGameModeAnnounceDisabled` (`server`)
    pub fn get_announcer_game_mode_announce_disabled(self) -> bool { unsafe { raw::dota_m_CDOTABaseGameMode_GetAnnouncerGameModeAnnounceDisabled(self.0) != 0 } }
    /// Set a different camera distance; dota default is 1134.
    ///
    /// VScript: `CDOTABaseGameMode:GetCameraDistanceOverride` (`server`)
    pub fn get_camera_distance_override(self) -> f32 { unsafe { raw::dota_m_CDOTABaseGameMode_GetCameraDistanceOverride(self.0) } }
    /// Get current derived stat value constant.
    ///
    /// VScript: `CDOTABaseGameMode:GetCustomAttributeDerivedStatValue` (`server`)
    pub fn get_custom_attribute_derived_stat_value(self, nDerivedStatType: i32) -> f32 { unsafe { raw::dota_m_CDOTABaseGameMode_GetCustomAttributeDerivedStatValue(self.0, nDerivedStatType) } }
    /// Get the current rate cooldown ticks down for items in the backpack.
    ///
    /// VScript: `CDOTABaseGameMode:GetCustomBackpackCooldownPercent` (`server`)
    pub fn get_custom_backpack_cooldown_percent(self) -> f32 { unsafe { raw::dota_m_CDOTABaseGameMode_GetCustomBackpackCooldownPercent(self.0) } }
    /// Get the current custom backpack swap cooldown.
    ///
    /// VScript: `CDOTABaseGameMode:GetCustomBackpackSwapCooldown` (`server`)
    pub fn get_custom_backpack_swap_cooldown(self) -> f32 { unsafe { raw::dota_m_CDOTABaseGameMode_GetCustomBackpackSwapCooldown(self.0) } }
    /// Turns on capability to define custom buyback cooldowns.
    ///
    /// VScript: `CDOTABaseGameMode:GetCustomBuybackCooldownEnabled` (`server`)
    pub fn get_custom_buyback_cooldown_enabled(self) -> bool { unsafe { raw::dota_m_CDOTABaseGameMode_GetCustomBuybackCooldownEnabled(self.0) != 0 } }
    /// Turns on capability to define custom buyback costs.
    ///
    /// VScript: `CDOTABaseGameMode:GetCustomBuybackCostEnabled` (`server`)
    pub fn get_custom_buyback_cost_enabled(self) -> bool { unsafe { raw::dota_m_CDOTABaseGameMode_GetCustomBuybackCostEnabled(self.0) != 0 } }
    /// Get the topbar score display value for dire.
    ///
    /// VScript: `CDOTABaseGameMode:GetCustomDireScore` (`server`)
    pub fn get_custom_dire_score(self) -> i32 { unsafe { raw::dota_m_CDOTABaseGameMode_GetCustomDireScore(self.0) } }
    /// Get the current custom glyph cooldown.
    ///
    /// VScript: `CDOTABaseGameMode:GetCustomGlyphCooldown` (`server`)
    pub fn get_custom_glyph_cooldown(self) -> f32 { unsafe { raw::dota_m_CDOTABaseGameMode_GetCustomGlyphCooldown(self.0) } }
    /// Allows definition of the max level heroes can achieve (default is 25).
    ///
    /// VScript: `CDOTABaseGameMode:GetCustomHeroMaxLevel` (`server`)
    pub fn get_custom_hero_max_level(self) -> i32 { unsafe { raw::dota_m_CDOTABaseGameMode_GetCustomHeroMaxLevel(self.0) } }
    /// Get the topbar score display value for radiant.
    ///
    /// VScript: `CDOTABaseGameMode:GetCustomRadiantScore` (`server`)
    pub fn get_custom_radiant_score(self) -> i32 { unsafe { raw::dota_m_CDOTABaseGameMode_GetCustomRadiantScore(self.0) } }
    /// Get the current custom scan cooldown.
    ///
    /// VScript: `CDOTABaseGameMode:GetCustomScanCooldown` (`server`)
    pub fn get_custom_scan_cooldown(self) -> f32 { unsafe { raw::dota_m_CDOTABaseGameMode_GetCustomScanCooldown(self.0) } }
    /// Get the rate at which the day/night cycle advances (1.0 = default).
    ///
    /// VScript: `CDOTABaseGameMode:GetDaynightCycleAdvanceRate` (`server`)
    pub fn get_daynight_cycle_advance_rate(self) -> f32 { unsafe { raw::dota_m_CDOTABaseGameMode_GetDaynightCycleAdvanceRate(self.0) } }
    /// Get the Game Seed passed from the GC.
    ///
    /// VScript: `CDOTABaseGameMode:GetEventGameSeed` (`server`)
    pub fn get_event_game_seed(self) -> i32 { unsafe { raw::dota_m_CDOTABaseGameMode_GetEventGameSeed(self.0) } }
    /// Get the Event Window Start Time passed from the GC.
    ///
    /// VScript: `CDOTABaseGameMode:GetEventWindowStartTime` (`server`)
    pub fn get_event_window_start_time(self) -> i32 { unsafe { raw::dota_m_CDOTABaseGameMode_GetEventWindowStartTime(self.0) } }
    /// Gets the fixed respawn time.
    ///
    /// VScript: `CDOTABaseGameMode:GetFixedRespawnTime` (`server`)
    pub fn get_fixed_respawn_time(self) -> f32 { unsafe { raw::dota_m_CDOTABaseGameMode_GetFixedRespawnTime(self.0) } }
    /// Turn the fog of war on or off.
    ///
    /// VScript: `CDOTABaseGameMode:GetFogOfWarDisabled` (`server`)
    pub fn get_fog_of_war_disabled(self) -> bool { unsafe { raw::dota_m_CDOTABaseGameMode_GetFogOfWarDisabled(self.0) != 0 } }
    /// Turn the sound when gold is acquired off/on.
    ///
    /// VScript: `CDOTABaseGameMode:GetGoldSoundDisabled` (`server`)
    pub fn get_gold_sound_disabled(self) -> bool { unsafe { raw::dota_m_CDOTABaseGameMode_GetGoldSoundDisabled(self.0) != 0 } }
    /// Returns the HUD element visibility.
    ///
    /// VScript: `CDOTABaseGameMode:GetHUDVisible` (`server`)
    pub fn get_hud_visible(self, iElement: i32) -> bool { unsafe { raw::dota_m_CDOTABaseGameMode_GetHUDVisible(self.0, iElement) != 0 } }
    /// Get the maximum attack speed for units.
    ///
    /// VScript: `CDOTABaseGameMode:GetMaximumAttackSpeed` (`server`)
    pub fn get_maximum_attack_speed(self) -> i32 { unsafe { raw::dota_m_CDOTABaseGameMode_GetMaximumAttackSpeed(self.0) } }
    /// Get the minimum attack speed for units.
    ///
    /// VScript: `CDOTABaseGameMode:GetMinimumAttackSpeed` (`server`)
    pub fn get_minimum_attack_speed(self) -> i32 { unsafe { raw::dota_m_CDOTABaseGameMode_GetMinimumAttackSpeed(self.0) } }
    /// Turn the panel for showing recommended items at the shop off/on.
    ///
    /// VScript: `CDOTABaseGameMode:GetRecommendedItemsDisabled` (`server`)
    pub fn get_recommended_items_disabled(self) -> bool { unsafe { raw::dota_m_CDOTABaseGameMode_GetRecommendedItemsDisabled(self.0) != 0 } }
    /// Returns the scale applied to non-fixed respawn times.
    ///
    /// VScript: `CDOTABaseGameMode:GetRespawnTimeScale` (`server`)
    pub fn get_respawn_time_scale(self) -> f32 { unsafe { raw::dota_m_CDOTABaseGameMode_GetRespawnTimeScale(self.0) } }
    /// Turn purchasing items to the stash off/on. If purchasing to the stash is off the player must be at a shop to purchase items.
    ///
    /// VScript: `CDOTABaseGameMode:GetStashPurchasingDisabled` (`server`)
    pub fn get_stash_purchasing_disabled(self) -> bool { unsafe { raw::dota_m_CDOTABaseGameMode_GetStashPurchasingDisabled(self.0) != 0 } }
    /// Hide the sticky item in the quickbuy.
    ///
    /// VScript: `CDOTABaseGameMode:GetStickyItemDisabled` (`server`)
    pub fn get_sticky_item_disabled(self) -> bool { unsafe { raw::dota_m_CDOTABaseGameMode_GetStickyItemDisabled(self.0) != 0 } }
    /// Override the values of the team values on the top game bar.
    ///
    /// VScript: `CDOTABaseGameMode:GetTopBarTeamValuesOverride` (`server`)
    pub fn get_top_bar_team_values_override(self) -> bool { unsafe { raw::dota_m_CDOTABaseGameMode_GetTopBarTeamValuesOverride(self.0) != 0 } }
    /// Turning on/off the team values on the top game bar.
    ///
    /// VScript: `CDOTABaseGameMode:GetTopBarTeamValuesVisible` (`server`)
    pub fn get_top_bar_team_values_visible(self) -> bool { unsafe { raw::dota_m_CDOTABaseGameMode_GetTopBarTeamValuesVisible(self.0) != 0 } }
    /// Gets whether tower backdoor protection is enabled or not.
    ///
    /// VScript: `CDOTABaseGameMode:GetTowerBackdoorProtectionEnabled` (`server`)
    pub fn get_tower_backdoor_protection_enabled(self) -> bool { unsafe { raw::dota_m_CDOTABaseGameMode_GetTowerBackdoorProtectionEnabled(self.0) != 0 } }
    /// Are custom-defined XP values for hero level ups in use?
    ///
    /// VScript: `CDOTABaseGameMode:GetUseCustomHeroLevels` (`server`)
    pub fn get_use_custom_hero_levels(self) -> bool { unsafe { raw::dota_m_CDOTABaseGameMode_GetUseCustomHeroLevels(self.0) != 0 } }
    /// Gets the time from game start during which water runes spawn.
    ///
    /// VScript: `CDOTABaseGameMode:GetWaterRuneLastSpawnTime` (`server`)
    pub fn get_water_rune_last_spawn_time(self) -> f32 { unsafe { raw::dota_m_CDOTABaseGameMode_GetWaterRuneLastSpawnTime(self.0) } }
    /// Const char* pszAbilityName.
    ///
    /// VScript: `CDOTABaseGameMode:IsAbilityUpgradeWhitelisted` (`server`)
    pub fn is_ability_upgrade_whitelisted(self, pszAbilityName: &str) -> bool { unsafe { raw::dota_m_CDOTABaseGameMode_IsAbilityUpgradeWhitelisted(self.0, pszAbilityName.as_ptr(), pszAbilityName.len()) != 0 } }
    /// Enables or disables buyback completely.
    ///
    /// VScript: `CDOTABaseGameMode:IsBuybackEnabled` (`server`)
    pub fn is_buyback_enabled(self) -> bool { unsafe { raw::dota_m_CDOTABaseGameMode_IsBuybackEnabled(self.0) != 0 } }
    /// Is the day/night cycle disabled?
    ///
    /// VScript: `CDOTABaseGameMode:IsDaynightCycleDisabled` (`server`)
    pub fn is_daynight_cycle_disabled(self) -> bool { unsafe { raw::dota_m_CDOTABaseGameMode_IsDaynightCycleDisabled(self.0) != 0 } }
    /// VScript: `CDOTABaseGameMode:IsMinimapFogOfWarDisabled`
    pub fn is_minimap_fog_of_war_disabled(self) -> bool { unsafe { raw::dota_m_CDOTABaseGameMode_IsMinimapFogOfWarDisabled(self.0) != 0 } }
    /// Set function and context for real time combat analyzer query failed.
    ///
    /// VScript: `CDOTABaseGameMode:ListenForQueryFailed` (`server`)
    pub fn listen_for_query_failed(self, hFunction: Entity, hContext: Entity) { unsafe { raw::dota_m_CDOTABaseGameMode_ListenForQueryFailed(self.0, hFunction.0, hContext.0) } }
    /// Set function and context for real time combat analyzer query progress changed.
    ///
    /// VScript: `CDOTABaseGameMode:ListenForQueryProgressChanged` (`server`)
    pub fn listen_for_query_progress_changed(self, hFunction: Entity, hContext: Entity) { unsafe { raw::dota_m_CDOTABaseGameMode_ListenForQueryProgressChanged(self.0, hFunction.0, hContext.0) } }
    /// Set function and context for real time combat analyzer query succeeded.
    ///
    /// VScript: `CDOTABaseGameMode:ListenForQuerySucceeded` (`server`)
    pub fn listen_for_query_succeeded(self, hFunction: Entity, hContext: Entity) { unsafe { raw::dota_m_CDOTABaseGameMode_ListenForQuerySucceeded(self.0, hFunction.0, hContext.0) } }
    /// Const char* pszAbilityName.
    ///
    /// VScript: `CDOTABaseGameMode:RemoveAbilityUpgradeFromWhitelist` (`server`)
    pub fn remove_ability_upgrade_from_whitelist(self, pszAbilityName: &str) { unsafe { raw::dota_m_CDOTABaseGameMode_RemoveAbilityUpgradeFromWhitelist(self.0, pszAbilityName.as_ptr(), pszAbilityName.len()) } }
    /// Remove an item to purchase at a custom shop.
    ///
    /// VScript: `CDOTABaseGameMode:RemoveItemFromCustomShop` (`server`)
    pub fn remove_item_from_custom_shop(self, pszItemName: &str, pszShopName: &str) { unsafe { raw::dota_m_CDOTABaseGameMode_RemoveItemFromCustomShop(self.0, pszItemName.as_ptr(), pszItemName.len(), pszShopName.as_ptr(), pszShopName.len()) } }
    /// Stop tracking a combat analyzer query.
    ///
    /// VScript: `CDOTABaseGameMode:RemoveRealTimeCombatAnalyzerQuery` (`server`)
    pub fn remove_real_time_combat_analyzer_query(self, nQueryID: i32) { unsafe { raw::dota_m_CDOTABaseGameMode_RemoveRealTimeCombatAnalyzerQuery(self.0, nQueryID) } }
    /// Set a filter function to control the tuning values that abilities use. (Modify the table and Return true to use new values, return false to use the old values).
    ///
    /// VScript: `CDOTABaseGameMode:SetAbilityTuningValueFilter` (`server`)
    pub fn set_ability_tuning_value_filter(self, hFunction: Entity, hContext: Entity) { unsafe { raw::dota_m_CDOTABaseGameMode_SetAbilityTuningValueFilter(self.0, hFunction.0, hContext.0) } }
    /// If set to true, neutral items will be dropped on killing neutral monsters.  Otherwise nothing will be dropped.
    ///
    /// VScript: `CDOTABaseGameMode:SetAllowNeutralItemDrops` (`server`)
    pub fn set_allow_neutral_item_drops(self, bEnabled: bool) { unsafe { raw::dota_m_CDOTABaseGameMode_SetAllowNeutralItemDrops(self.0, if bEnabled { 1 } else { 0 }) } }
    /// Show the player hero's inventory in the HUD, regardless of what unit is selected.
    ///
    /// VScript: `CDOTABaseGameMode:SetAlwaysShowPlayerInventory` (`server`)
    pub fn set_always_show_player_inventory(self, bAlwaysShow: bool) { unsafe { raw::dota_m_CDOTABaseGameMode_SetAlwaysShowPlayerInventory(self.0, if bAlwaysShow { 1 } else { 0 }) } }
    /// Set whether player names are always shown, regardless of client setting.
    ///
    /// VScript: `CDOTABaseGameMode:SetAlwaysShowPlayerNames` (`server`)
    pub fn set_always_show_player_names(self, bEnabled: bool) { unsafe { raw::dota_m_CDOTABaseGameMode_SetAlwaysShowPlayerNames(self.0, if bEnabled { 1 } else { 0 }) } }
    /// Mutes the in-game announcer.
    ///
    /// VScript: `CDOTABaseGameMode:SetAnnouncerDisabled` (`server`)
    pub fn set_announcer_disabled(self, bDisabled: bool) { unsafe { raw::dota_m_CDOTABaseGameMode_SetAnnouncerDisabled(self.0, if bDisabled { 1 } else { 0 }) } }
    /// Disables the announcer announcing the mode / saying Choose Your Hero on start of custom games.
    ///
    /// VScript: `CDOTABaseGameMode:SetAnnouncerGameModeAnnounceDisabled` (`server`)
    pub fn set_announcer_game_mode_announce_disabled(self, bDisabled: bool) { unsafe { raw::dota_m_CDOTABaseGameMode_SetAnnouncerGameModeAnnounceDisabled(self.0, if bDisabled { 1 } else { 0 }) } }
    /// Enables/Disables bots in custom games. Note: this will only work with default heroes in the dota map.
    ///
    /// VScript: `CDOTABaseGameMode:SetBotThinkingEnabled` (`server`)
    pub fn set_bot_thinking_enabled(self, bEnabled: bool) { unsafe { raw::dota_m_CDOTABaseGameMode_SetBotThinkingEnabled(self.0, if bEnabled { 1 } else { 0 }) } }
    /// Set if the bots should try their best to push with a human player.
    ///
    /// VScript: `CDOTABaseGameMode:SetBotsAlwaysPushWithHuman` (`server`)
    pub fn set_bots_always_push_with_human(self, bAlwaysPush: bool) { unsafe { raw::dota_m_CDOTABaseGameMode_SetBotsAlwaysPushWithHuman(self.0, if bAlwaysPush { 1 } else { 0 }) } }
    /// Set if bots should enable their late game behavior.
    ///
    /// VScript: `CDOTABaseGameMode:SetBotsInLateGame` (`server`)
    pub fn set_bots_in_late_game(self, bLateGame: bool) { unsafe { raw::dota_m_CDOTABaseGameMode_SetBotsInLateGame(self.0, if bLateGame { 1 } else { 0 }) } }
    /// Set the max tier of tower that bots want to push. (-1 to disable).
    ///
    /// VScript: `CDOTABaseGameMode:SetBotsMaxPushTier` (`server`)
    pub fn set_bots_max_push_tier(self, nMaxTier: i32) { unsafe { raw::dota_m_CDOTABaseGameMode_SetBotsMaxPushTier(self.0, nMaxTier) } }
    /// Set a filter function to control the behavior when a bounty rune is picked up. (Modify the table and Return true to use new values, return false to cancel the event).
    ///
    /// VScript: `CDOTABaseGameMode:SetBountyRunePickupFilter` (`server`)
    pub fn set_bounty_rune_pickup_filter(self, hFunction: Entity, hContext: Entity) { unsafe { raw::dota_m_CDOTABaseGameMode_SetBountyRunePickupFilter(self.0, hFunction.0, hContext.0) } }
    /// Set bounty rune spawn rate.
    ///
    /// VScript: `CDOTABaseGameMode:SetBountyRuneSpawnInterval` (`server`)
    pub fn set_bounty_rune_spawn_interval(self, flInterval: f32) { unsafe { raw::dota_m_CDOTABaseGameMode_SetBountyRuneSpawnInterval(self.0, flInterval) } }
    /// Enables or disables buyback completely.
    ///
    /// VScript: `CDOTABaseGameMode:SetBuybackEnabled` (`server`)
    pub fn set_buyback_enabled(self, bEnabled: bool) { unsafe { raw::dota_m_CDOTABaseGameMode_SetBuybackEnabled(self.0, if bEnabled { 1 } else { 0 }) } }
    /// Set a different camera distance; dota default is 1134.
    ///
    /// VScript: `CDOTABaseGameMode:SetCameraDistanceOverride` (`server`)
    pub fn set_camera_distance_override(self, flCameraDistanceOverride: f32) { unsafe { raw::dota_m_CDOTABaseGameMode_SetCameraDistanceOverride(self.0, flCameraDistanceOverride) } }
    /// Set a different camera smooth count; dota default is 8.
    ///
    /// VScript: `CDOTABaseGameMode:SetCameraSmoothCountOverride` (`server`)
    pub fn set_camera_smooth_count_override(self, nSmoothCount: i32) { unsafe { raw::dota_m_CDOTABaseGameMode_SetCameraSmoothCountOverride(self.0, nSmoothCount) } }
    /// Sets the camera Z range.
    ///
    /// VScript: `CDOTABaseGameMode:SetCameraZRange` (`server`)
    pub fn set_camera_z_range(self, flMinZ: f32, flMaxZ: f32) { unsafe { raw::dota_m_CDOTABaseGameMode_SetCameraZRange(self.0, flMinZ, flMaxZ) } }
    /// Bool bAllow.
    ///
    /// VScript: `CDOTABaseGameMode:SetCanSellAnywhere` (`server`)
    pub fn set_can_sell_anywhere(self, bAllow: bool) { unsafe { raw::dota_m_CDOTABaseGameMode_SetCanSellAnywhere(self.0, if bAllow { 1 } else { 0 }) } }
    /// Modify derived stat value constants.
    ///
    /// VScript: `CDOTABaseGameMode:SetCustomAttributeDerivedStatValue` (`server`)
    pub fn set_custom_attribute_derived_stat_value(self, nStatType: i32, flNewValue: f32) { unsafe { raw::dota_m_CDOTABaseGameMode_SetCustomAttributeDerivedStatValue(self.0, nStatType, flNewValue) } }
    /// Set the rate cooldown ticks down for items in the backpack.
    ///
    /// VScript: `CDOTABaseGameMode:SetCustomBackpackCooldownPercent` (`server`)
    pub fn set_custom_backpack_cooldown_percent(self, flPercent: f32) { unsafe { raw::dota_m_CDOTABaseGameMode_SetCustomBackpackCooldownPercent(self.0, flPercent) } }
    /// Set a custom cooldown for swapping items into the backpack.
    ///
    /// VScript: `CDOTABaseGameMode:SetCustomBackpackSwapCooldown` (`server`)
    pub fn set_custom_backpack_swap_cooldown(self, flCooldown: f32) { unsafe { raw::dota_m_CDOTABaseGameMode_SetCustomBackpackSwapCooldown(self.0, flCooldown) } }
    /// Turns on capability to define custom buyback cooldowns.
    ///
    /// VScript: `CDOTABaseGameMode:SetCustomBuybackCooldownEnabled` (`server`)
    pub fn set_custom_buyback_cooldown_enabled(self, bEnabled: bool) { unsafe { raw::dota_m_CDOTABaseGameMode_SetCustomBuybackCooldownEnabled(self.0, if bEnabled { 1 } else { 0 }) } }
    /// Turns on capability to define custom buyback costs.
    ///
    /// VScript: `CDOTABaseGameMode:SetCustomBuybackCostEnabled` (`server`)
    pub fn set_custom_buyback_cost_enabled(self, bEnabled: bool) { unsafe { raw::dota_m_CDOTABaseGameMode_SetCustomBuybackCostEnabled(self.0, if bEnabled { 1 } else { 0 }) } }
    /// Sets the topbar score display value for dire.
    ///
    /// VScript: `CDOTABaseGameMode:SetCustomDireScore` (`server`)
    pub fn set_custom_dire_score(self, nScore: i32) { unsafe { raw::dota_m_CDOTABaseGameMode_SetCustomDireScore(self.0, nScore) } }
    /// Force all players to use the specified hero and disable the normal hero selection process. Must be used before hero selection.
    ///
    /// VScript: `CDOTABaseGameMode:SetCustomGameForceHero` (`server`)
    pub fn set_custom_game_force_hero(self, pHeroName: &str) { unsafe { raw::dota_m_CDOTABaseGameMode_SetCustomGameForceHero(self.0, pHeroName.as_ptr(), pHeroName.len()) } }
    /// Set a custom cooldown for team Glyph ability.
    ///
    /// VScript: `CDOTABaseGameMode:SetCustomGlyphCooldown` (`server`)
    pub fn set_custom_glyph_cooldown(self, flCooldown: f32) { unsafe { raw::dota_m_CDOTABaseGameMode_SetCustomGlyphCooldown(self.0, flCooldown) } }
    /// VScript: `CDOTABaseGameMode:SetCustomGlyphMaxCharges`
    pub fn set_custom_glyph_max_charges(self, iMaxCharges: i32) { unsafe { raw::dota_m_CDOTABaseGameMode_SetCustomGlyphMaxCharges(self.0, iMaxCharges) } }
    /// Allows definition of the max level heroes can achieve (default is 25).
    ///
    /// VScript: `CDOTABaseGameMode:SetCustomHeroMaxLevel` (`server`)
    pub fn set_custom_hero_max_level(self, arg1: i32) { unsafe { raw::dota_m_CDOTABaseGameMode_SetCustomHeroMaxLevel(self.0, arg1) } }
    /// Sets the topbar score display value for radiant.
    ///
    /// VScript: `CDOTABaseGameMode:SetCustomRadiantScore` (`server`)
    pub fn set_custom_radiant_score(self, nScore: i32) { unsafe { raw::dota_m_CDOTABaseGameMode_SetCustomRadiantScore(self.0, nScore) } }
    /// Set a custom cooldown for team Scan ability.
    ///
    /// VScript: `CDOTABaseGameMode:SetCustomScanCooldown` (`server`)
    pub fn set_custom_scan_cooldown(self, flCooldown: f32) { unsafe { raw::dota_m_CDOTABaseGameMode_SetCustomScanCooldown(self.0, flCooldown) } }
    /// Set a custom max charges for team Scan ability.
    ///
    /// VScript: `CDOTABaseGameMode:SetCustomScanMaxCharges` (`server`)
    pub fn set_custom_scan_max_charges(self, iMaxCharges: i32) { unsafe { raw::dota_m_CDOTABaseGameMode_SetCustomScanMaxCharges(self.0, iMaxCharges) } }
    /// Set the effect used as a custom weather effect, when units are on non-default terrain, in this mode.
    ///
    /// VScript: `CDOTABaseGameMode:SetCustomTerrainWeatherEffect` (`server`)
    pub fn set_custom_terrain_weather_effect(self, pszEffectName: &str) { unsafe { raw::dota_m_CDOTABaseGameMode_SetCustomTerrainWeatherEffect(self.0, pszEffectName.as_ptr(), pszEffectName.len()) } }
    /// Allows definition of a table of hero XP values. Requires `SetUseCustomHeroLevels` to be enabled.
    ///
    /// VScript: `CDOTABaseGameMode:SetCustomXPRequiredToReachNextLevel` (`server`)
    pub fn set_custom_xp_required_to_reach_next_level(self, hTable: Entity) { unsafe { raw::dota_m_CDOTABaseGameMode_SetCustomXPRequiredToReachNextLevel(self.0, hTable.0) } }
    /// Set a filter function to control the behavior when a unit takes damage. (Modify the table and Return true to use new values, return false to cancel the event).
    ///
    /// VScript: `CDOTABaseGameMode:SetDamageFilter` (`server`)
    pub fn set_damage_filter(self, hFunction: Entity, hContext: Entity) { unsafe { raw::dota_m_CDOTABaseGameMode_SetDamageFilter(self.0, hFunction.0, hContext.0) } }
    /// Sets the rate at which the day/night cycle advances (1.0 = default).
    ///
    /// VScript: `CDOTABaseGameMode:SetDaynightCycleAdvanceRate` (`server`)
    pub fn set_daynight_cycle_advance_rate(self, flRate: f32) { unsafe { raw::dota_m_CDOTABaseGameMode_SetDaynightCycleAdvanceRate(self.0, flRate) } }
    /// Enable or disable the day/night cycle.
    ///
    /// VScript: `CDOTABaseGameMode:SetDaynightCycleDisabled` (`server`)
    pub fn set_daynight_cycle_disabled(self, bDisable: bool) { unsafe { raw::dota_m_CDOTABaseGameMode_SetDaynightCycleDisabled(self.0, if bDisable { 1 } else { 0 }) } }
    /// Specify whether the full screen death overlay effect plays when the selected hero dies.
    ///
    /// VScript: `CDOTABaseGameMode:SetDeathOverlayDisabled` (`server`)
    pub fn set_death_overlay_disabled(self, bDisabled: bool) { unsafe { raw::dota_m_CDOTABaseGameMode_SetDeathOverlayDisabled(self.0, if bDisabled { 1 } else { 0 }) } }
    /// Disables chat tips on death.
    ///
    /// VScript: `CDOTABaseGameMode:SetDeathTipsDisabled` (`server`)
    pub fn set_death_tips_disabled(self, bDisabled: bool) { unsafe { raw::dota_m_CDOTABaseGameMode_SetDeathTipsDisabled(self.0, if bDisabled { 1 } else { 0 }) } }
    /// Sets the default sticky item in the quickbuy.
    ///
    /// VScript: `CDOTABaseGameMode:SetDefaultStickyItem` (`server`)
    pub fn set_default_sticky_item(self, pItem: &str) { unsafe { raw::dota_m_CDOTABaseGameMode_SetDefaultStickyItem(self.0, pItem.as_ptr(), pItem.len()) } }
    /// Set drafting hero banning time.
    ///
    /// VScript: `CDOTABaseGameMode:SetDraftingBanningTimeOverride` (`server`)
    pub fn set_drafting_banning_time_override(self, flValue: f32) { unsafe { raw::dota_m_CDOTABaseGameMode_SetDraftingBanningTimeOverride(self.0, flValue) } }
    /// Set drafting hero pick time.
    ///
    /// VScript: `CDOTABaseGameMode:SetDraftingHeroPickSelectTimeOverride` (`server`)
    pub fn set_drafting_hero_pick_select_time_override(self, flValue: f32) { unsafe { raw::dota_m_CDOTABaseGameMode_SetDraftingHeroPickSelectTimeOverride(self.0, flValue) } }
    /// Set a filter function to control the behavior when a unit picks up an item. (Modify the table and Return true to use new values, return false to cancel the event).
    ///
    /// VScript: `CDOTABaseGameMode:SetExecuteOrderFilter` (`server`)
    pub fn set_execute_order_filter(self, hFunction: Entity, hContext: Entity) { unsafe { raw::dota_m_CDOTABaseGameMode_SetExecuteOrderFilter(self.0, hFunction.0, hContext.0) } }
    /// Set a fixed delay for all players to respawn after.
    ///
    /// VScript: `CDOTABaseGameMode:SetFixedRespawnTime` (`server`)
    pub fn set_fixed_respawn_time(self, flFixedRespawnTime: f32) { unsafe { raw::dota_m_CDOTABaseGameMode_SetFixedRespawnTime(self.0, flFixedRespawnTime) } }
    /// Turn the fog of war on or off.
    ///
    /// VScript: `CDOTABaseGameMode:SetFogOfWarDisabled` (`server`)
    pub fn set_fog_of_war_disabled(self, bDisabled: bool) { unsafe { raw::dota_m_CDOTABaseGameMode_SetFogOfWarDisabled(self.0, if bDisabled { 1 } else { 0 }) } }
    /// Prevent users from using the right click deny setting.
    ///
    /// VScript: `CDOTABaseGameMode:SetForceRightClickAttackDisabled` (`server`)
    pub fn set_force_right_click_attack_disabled(self, bDisabled: bool) { unsafe { raw::dota_m_CDOTABaseGameMode_SetForceRightClickAttackDisabled(self.0, if bDisabled { 1 } else { 0 }) } }
    /// Specify a HUD skin that is forced on for this game mode.
    ///
    /// VScript: `CDOTABaseGameMode:SetForcedHUDSkin` (`server`)
    pub fn set_forced_hud_skin(self, pValue: &str) { unsafe { raw::dota_m_CDOTABaseGameMode_SetForcedHUDSkin(self.0, pValue.as_ptr(), pValue.len()) } }
    /// Caps the number of players spawned when the game is reset. Used in tutorials where players are spawned in the script.
    ///
    /// VScript: `CDOTABaseGameMode:SetForcedHeroCapOnReset` (`server`)
    pub fn set_forced_hero_cap_on_reset(self, cap: i32) { unsafe { raw::dota_m_CDOTABaseGameMode_SetForcedHeroCapOnReset(self.0, cap) } }
    /// Set the constant rate that the fountain will regen mana. (-1 for default).
    ///
    /// VScript: `CDOTABaseGameMode:SetFountainConstantManaRegen` (`server`)
    pub fn set_fountain_constant_mana_regen(self, flConstantManaRegen: f32) { unsafe { raw::dota_m_CDOTABaseGameMode_SetFountainConstantManaRegen(self.0, flConstantManaRegen) } }
    /// Set the percentage rate that the fountain will regen health. (-1 for default).
    ///
    /// VScript: `CDOTABaseGameMode:SetFountainPercentageHealthRegen` (`server`)
    pub fn set_fountain_percentage_health_regen(self, flPercentageHealthRegen: f32) { unsafe { raw::dota_m_CDOTABaseGameMode_SetFountainPercentageHealthRegen(self.0, flPercentageHealthRegen) } }
    /// Set the percentage rate that the fountain will regen mana. (-1 for default).
    ///
    /// VScript: `CDOTABaseGameMode:SetFountainPercentageManaRegen` (`server`)
    pub fn set_fountain_percentage_mana_regen(self, flPercentageManaRegen: f32) { unsafe { raw::dota_m_CDOTABaseGameMode_SetFountainPercentageManaRegen(self.0, flPercentageManaRegen) } }
    /// If set to true, enable 7.23 free courier mode.
    ///
    /// VScript: `CDOTABaseGameMode:SetFreeCourierModeEnabled` (`server`)
    pub fn set_free_courier_mode_enabled(self, bEnabled: bool) { unsafe { raw::dota_m_CDOTABaseGameMode_SetFreeCourierModeEnabled(self.0, if bEnabled { 1 } else { 0 }) } }
    /// Allows clicks on friendly buildings to be handled normally.
    ///
    /// VScript: `CDOTABaseGameMode:SetFriendlyBuildingMoveToEnabled` (`server`)
    pub fn set_friendly_building_move_to_enabled(self, bEnabled: bool) { unsafe { raw::dota_m_CDOTABaseGameMode_SetFriendlyBuildingMoveToEnabled(self.0, if bEnabled { 1 } else { 0 }) } }
    /// Bool bGive.
    ///
    /// VScript: `CDOTABaseGameMode:SetGiveFreeTPOnDeath` (`server`)
    pub fn set_give_free_tp_on_death(self, bGive: bool) { unsafe { raw::dota_m_CDOTABaseGameMode_SetGiveFreeTPOnDeath(self.0, if bGive { 1 } else { 0 }) } }
    /// Turn the sound when gold is acquired off/on.
    ///
    /// VScript: `CDOTABaseGameMode:SetGoldSoundDisabled` (`server`)
    pub fn set_gold_sound_disabled(self, bDisabled: bool) { unsafe { raw::dota_m_CDOTABaseGameMode_SetGoldSoundDisabled(self.0, if bDisabled { 1 } else { 0 }) } }
    /// Set the HUD element visibility.
    ///
    /// VScript: `CDOTABaseGameMode:SetHUDVisible` (`server`)
    pub fn set_hud_visible(self, iHUDElement: i32, bVisible: bool) { unsafe { raw::dota_m_CDOTABaseGameMode_SetHUDVisible(self.0, iHUDElement, if bVisible { 1 } else { 0 }) } }
    /// Set a filter function to control the behavior when a unit heals. (Modify the table and Return true to use new values, return false to cancel the event).
    ///
    /// VScript: `CDOTABaseGameMode:SetHealingFilter` (`server`)
    pub fn set_healing_filter(self, hFunction: Entity, hContext: Entity) { unsafe { raw::dota_m_CDOTABaseGameMode_SetHealingFilter(self.0, hFunction.0, hContext.0) } }
    /// Specify whether the default combat events will show in the HUD.
    ///
    /// VScript: `CDOTABaseGameMode:SetHudCombatEventsDisabled` (`server`)
    pub fn set_hud_combat_events_disabled(self, bDisabled: bool) { unsafe { raw::dota_m_CDOTABaseGameMode_SetHudCombatEventsDisabled(self.0, if bDisabled { 1 } else { 0 }) } }
    /// Set the amount blocked innately by melee heroes.
    ///
    /// VScript: `CDOTABaseGameMode:SetInnateMeleeDamageBlockAmount` (`server`)
    pub fn set_innate_melee_damage_block_amount(self, nAmount: i32) { unsafe { raw::dota_m_CDOTABaseGameMode_SetInnateMeleeDamageBlockAmount(self.0, nAmount) } }
    /// Set the amount innately blocked by melee heroes gained per level.
    ///
    /// VScript: `CDOTABaseGameMode:SetInnateMeleeDamageBlockPerLevelAmount` (`server`)
    pub fn set_innate_melee_damage_block_per_level_amount(self, nPerLevelAmount: i32) { unsafe { raw::dota_m_CDOTABaseGameMode_SetInnateMeleeDamageBlockPerLevelAmount(self.0, nPerLevelAmount) } }
    /// Set the percent chance a melee hero will innately block damage.
    ///
    /// VScript: `CDOTABaseGameMode:SetInnateMeleeDamageBlockPercent` (`server`)
    pub fn set_innate_melee_damage_block_percent(self, nPercent: i32) { unsafe { raw::dota_m_CDOTABaseGameMode_SetInnateMeleeDamageBlockPercent(self.0, nPercent) } }
    /// Set a filter function to control what happens to items that are added to an inventory, return false to cancel the event.
    ///
    /// VScript: `CDOTABaseGameMode:SetItemAddedToInventoryFilter` (`server`)
    pub fn set_item_added_to_inventory_filter(self, hFunction: Entity, hContext: Entity) { unsafe { raw::dota_m_CDOTABaseGameMode_SetItemAddedToInventoryFilter(self.0, hFunction.0, hContext.0) } }
    /// Set whether tombstones can be channeled to be removed by enemy heroes.
    ///
    /// VScript: `CDOTABaseGameMode:SetKillableTombstones` (`server`)
    pub fn set_killable_tombstones(self, bEnabled: bool) { unsafe { raw::dota_m_CDOTABaseGameMode_SetKillableTombstones(self.0, if bEnabled { 1 } else { 0 }) } }
    /// Mutes the in-game killing spree announcer.
    ///
    /// VScript: `CDOTABaseGameMode:SetKillingSpreeAnnouncerDisabled` (`server`)
    pub fn set_killing_spree_announcer_disabled(self, bDisabled: bool) { unsafe { raw::dota_m_CDOTABaseGameMode_SetKillingSpreeAnnouncerDisabled(self.0, if bDisabled { 1 } else { 0 }) } }
    /// Use to disable gold loss on death.
    ///
    /// VScript: `CDOTABaseGameMode:SetLoseGoldOnDeath` (`server`)
    pub fn set_lose_gold_on_death(self, bEnabled: bool) { unsafe { raw::dota_m_CDOTABaseGameMode_SetLoseGoldOnDeath(self.0, if bEnabled { 1 } else { 0 }) } }
    /// VScript: `CDOTABaseGameMode:SetLuaGameMode` (`server`)
    pub fn set_lua_game_mode(self, hScript: Entity) { unsafe { raw::dota_m_CDOTABaseGameMode_SetLuaGameMode(self.0, hScript.0) } }
    /// Set the maximum attack speed for units.
    ///
    /// VScript: `CDOTABaseGameMode:SetMaximumAttackSpeed` (`server`)
    pub fn set_maximum_attack_speed(self, nMaxSpeed: i32) { unsafe { raw::dota_m_CDOTABaseGameMode_SetMaximumAttackSpeed(self.0, nMaxSpeed) } }
    /// VScript: `CDOTABaseGameMode:SetMinimapFogOfWarDisabled`
    pub fn set_minimap_fog_of_war_disabled(self, bDisable: bool) { unsafe { raw::dota_m_CDOTABaseGameMode_SetMinimapFogOfWarDisabled(self.0, if bDisable { 1 } else { 0 }) } }
    /// Set the minimum attack speed for units.
    ///
    /// VScript: `CDOTABaseGameMode:SetMinimumAttackSpeed` (`server`)
    pub fn set_minimum_attack_speed(self, nMinSpeed: i32) { unsafe { raw::dota_m_CDOTABaseGameMode_SetMinimumAttackSpeed(self.0, nMinSpeed) } }
    /// Set a filter function to control modifiers that are gained, return false to destroy modifier.
    ///
    /// VScript: `CDOTABaseGameMode:SetModifierGainedFilter` (`server`)
    pub fn set_modifier_gained_filter(self, hFunction: Entity, hContext: Entity) { unsafe { raw::dota_m_CDOTABaseGameMode_SetModifierGainedFilter(self.0, hFunction.0, hContext.0) } }
    /// Set a filter function to control the behavior when a hero's experience is modified. (Modify the table and Return true to use new values, return false to cancel the event).
    ///
    /// VScript: `CDOTABaseGameMode:SetModifyExperienceFilter` (`server`)
    pub fn set_modify_experience_filter(self, hFunction: Entity, hContext: Entity) { unsafe { raw::dota_m_CDOTABaseGameMode_SetModifyExperienceFilter(self.0, hFunction.0, hContext.0) } }
    /// Set a filter function to control the behavior when a hero's gold is modified. (Modify the table and Return true to use new values, return false to cancel the event).
    ///
    /// VScript: `CDOTABaseGameMode:SetModifyGoldFilter` (`server`)
    pub fn set_modify_gold_filter(self, hFunction: Entity, hContext: Entity) { unsafe { raw::dota_m_CDOTABaseGameMode_SetModifyGoldFilter(self.0, hFunction.0, hContext.0) } }
    /// When enabled, undiscovered items in the neutral item stash are hidden.
    ///
    /// VScript: `CDOTABaseGameMode:SetNeutralItemHideUndiscoveredEnabled` (`server`)
    pub fn set_neutral_item_hide_undiscovered_enabled(self, bEnable: bool) { unsafe { raw::dota_m_CDOTABaseGameMode_SetNeutralItemHideUndiscoveredEnabled(self.0, if bEnable { 1 } else { 0 }) } }
    /// Allow items to be sent to the neutral stash.
    ///
    /// VScript: `CDOTABaseGameMode:SetNeutralStashEnabled` (`server`)
    pub fn set_neutral_stash_enabled(self, bEnable: bool) { unsafe { raw::dota_m_CDOTABaseGameMode_SetNeutralStashEnabled(self.0, if bEnable { 1 } else { 0 }) } }
    /// When enabled, the all neutral items tab cannot be viewed.
    ///
    /// VScript: `CDOTABaseGameMode:SetNeutralStashTeamViewOnlyEnabled` (`server`)
    pub fn set_neutral_stash_team_view_only_enabled(self, bEnable: bool) { unsafe { raw::dota_m_CDOTABaseGameMode_SetNeutralStashTeamViewOnlyEnabled(self.0, if bEnable { 1 } else { 0 }) } }
    /// Set an override for the default selection entity, instead of each player's hero.
    ///
    /// VScript: `CDOTABaseGameMode:SetOverrideSelectionEntity` (`server`)
    pub fn set_override_selection_entity(self, hOverrideEntity: Entity) { unsafe { raw::dota_m_CDOTABaseGameMode_SetOverrideSelectionEntity(self.0, hOverrideEntity.0) } }
    /// Set pausing enabled/disabled.
    ///
    /// VScript: `CDOTABaseGameMode:SetPauseEnabled` (`server`)
    pub fn set_pause_enabled(self, bEnabled: bool) { unsafe { raw::dota_m_CDOTABaseGameMode_SetPauseEnabled(self.0, if bEnabled { 1 } else { 0 }) } }
    /// Bool bFilter.
    ///
    /// VScript: `CDOTABaseGameMode:SetPlayerHeroAvailabilityFiltered` (`server`)
    pub fn set_player_hero_availability_filtered(self, bFilter: bool) { unsafe { raw::dota_m_CDOTABaseGameMode_SetPlayerHeroAvailabilityFiltered(self.0, if bFilter { 1 } else { 0 }) } }
    /// Set power rune spawn rate.
    ///
    /// VScript: `CDOTABaseGameMode:SetPowerRuneSpawnInterval` (`server`)
    pub fn set_power_rune_spawn_interval(self, flInterval: f32) { unsafe { raw::dota_m_CDOTABaseGameMode_SetPowerRuneSpawnInterval(self.0, flInterval) } }
    /// Disables bonus items for randoming a hero.
    ///
    /// VScript: `CDOTABaseGameMode:SetRandomHeroBonusItemGrantDisabled` (`server`)
    pub fn set_random_hero_bonus_item_grant_disabled(self, bDisabled: bool) { unsafe { raw::dota_m_CDOTABaseGameMode_SetRandomHeroBonusItemGrantDisabled(self.0, if bDisabled { 1 } else { 0 }) } }
    /// Turn the panel for showing recommended items at the shop off/on.
    ///
    /// VScript: `CDOTABaseGameMode:SetRecommendedItemsDisabled` (`server`)
    pub fn set_recommended_items_disabled(self, bDisabled: bool) { unsafe { raw::dota_m_CDOTABaseGameMode_SetRecommendedItemsDisabled(self.0, if bDisabled { 1 } else { 0 }) } }
    /// Make it so illusions are immediately removed upon death, rather than sticking around for a few seconds.
    ///
    /// VScript: `CDOTABaseGameMode:SetRemoveIllusionsOnDeath` (`server`)
    pub fn set_remove_illusions_on_death(self, bRemove: bool) { unsafe { raw::dota_m_CDOTABaseGameMode_SetRemoveIllusionsOnDeath(self.0, if bRemove { 1 } else { 0 }) } }
    /// Sets the scale applied to non-fixed respawn times. 1 = default DOTA respawn calculations.
    ///
    /// VScript: `CDOTABaseGameMode:SetRespawnTimeScale` (`server`)
    pub fn set_respawn_time_scale(self, flValue: f32) { unsafe { raw::dota_m_CDOTABaseGameMode_SetRespawnTimeScale(self.0, flValue) } }
    /// Set if a given type of rune is enabled.
    ///
    /// VScript: `CDOTABaseGameMode:SetRuneEnabled` (`server`)
    pub fn set_rune_enabled(self, nRune: i32, bEnabled: bool) { unsafe { raw::dota_m_CDOTABaseGameMode_SetRuneEnabled(self.0, nRune, if bEnabled { 1 } else { 0 }) } }
    /// Set a filter function to control what rune spawns. (Modify the table and Return true to use new values, return false to cancel the event).
    ///
    /// VScript: `CDOTABaseGameMode:SetRuneSpawnFilter` (`server`)
    pub fn set_rune_spawn_filter(self, hFunction: Entity, hContext: Entity) { unsafe { raw::dota_m_CDOTABaseGameMode_SetRuneSpawnFilter(self.0, hFunction.0, hContext.0) } }
    /// Enable/disable gold penalty for late picking.
    ///
    /// VScript: `CDOTABaseGameMode:SetSelectionGoldPenaltyEnabled` (`server`)
    pub fn set_selection_gold_penalty_enabled(self, bEnabled: bool) { unsafe { raw::dota_m_CDOTABaseGameMode_SetSelectionGoldPenaltyEnabled(self.0, if bEnabled { 1 } else { 0 }) } }
    /// Allow items to be sent to the stash.
    ///
    /// VScript: `CDOTABaseGameMode:SetSendToStashEnabled` (`server`)
    pub fn set_send_to_stash_enabled(self, bEnable: bool) { unsafe { raw::dota_m_CDOTABaseGameMode_SetSendToStashEnabled(self.0, if bEnable { 1 } else { 0 }) } }
    /// Turn purchasing items to the stash off/on. If purchasing to the stash is off the player must be at a shop to purchase items.
    ///
    /// VScript: `CDOTABaseGameMode:SetStashPurchasingDisabled` (`server`)
    pub fn set_stash_purchasing_disabled(self, bDisabled: bool) { unsafe { raw::dota_m_CDOTABaseGameMode_SetStashPurchasingDisabled(self.0, if bDisabled { 1 } else { 0 }) } }
    /// Hide the sticky item in the quickbuy.
    ///
    /// VScript: `CDOTABaseGameMode:SetStickyItemDisabled` (`server`)
    pub fn set_sticky_item_disabled(self, bDisabled: bool) { unsafe { raw::dota_m_CDOTABaseGameMode_SetStickyItemDisabled(self.0, if bDisabled { 1 } else { 0 }) } }
    /// Sets the item which goes in the TP scroll slot.
    ///
    /// VScript: `CDOTABaseGameMode:SetTPScrollSlotItemOverride` (`server`)
    pub fn set_tp_scroll_slot_item_override(self, pItemName: &str) { unsafe { raw::dota_m_CDOTABaseGameMode_SetTPScrollSlotItemOverride(self.0, pItemName.as_ptr(), pItemName.len()) } }
    /// Set the team values on the top game bar.
    ///
    /// VScript: `CDOTABaseGameMode:SetTopBarTeamValue` (`server`)
    pub fn set_top_bar_team_value(self, iTeam: i32, nValue: i32) { unsafe { raw::dota_m_CDOTABaseGameMode_SetTopBarTeamValue(self.0, iTeam, nValue) } }
    /// Override the values of the team values on the top game bar.
    ///
    /// VScript: `CDOTABaseGameMode:SetTopBarTeamValuesOverride` (`server`)
    pub fn set_top_bar_team_values_override(self, bOverride: bool) { unsafe { raw::dota_m_CDOTABaseGameMode_SetTopBarTeamValuesOverride(self.0, if bOverride { 1 } else { 0 }) } }
    /// Turning on/off the team values on the top game bar.
    ///
    /// VScript: `CDOTABaseGameMode:SetTopBarTeamValuesVisible` (`server`)
    pub fn set_top_bar_team_values_visible(self, bVisible: bool) { unsafe { raw::dota_m_CDOTABaseGameMode_SetTopBarTeamValuesVisible(self.0, if bVisible { 1 } else { 0 }) } }
    /// Enables/Disables tower backdoor protection.
    ///
    /// VScript: `CDOTABaseGameMode:SetTowerBackdoorProtectionEnabled` (`server`)
    pub fn set_tower_backdoor_protection_enabled(self, bEnabled: bool) { unsafe { raw::dota_m_CDOTABaseGameMode_SetTowerBackdoorProtectionEnabled(self.0, if bEnabled { 1 } else { 0 }) } }
    /// Set a filter function to control when tracking projectiles are launched. (Modify the table and Return true to use new values, return false to cancel the event).
    ///
    /// VScript: `CDOTABaseGameMode:SetTrackingProjectileFilter` (`server`)
    pub fn set_tracking_projectile_filter(self, hFunction: Entity, hContext: Entity) { unsafe { raw::dota_m_CDOTABaseGameMode_SetTrackingProjectileFilter(self.0, hFunction.0, hContext.0) } }
    /// Enable or disable unseen fog of war. When enabled parts of the map the player has never seen will be completely hidden by fog of war.
    ///
    /// VScript: `CDOTABaseGameMode:SetUnseenFogOfWarEnabled` (`server`)
    pub fn set_unseen_fog_of_war_enabled(self, bEnabled: bool) { unsafe { raw::dota_m_CDOTABaseGameMode_SetUnseenFogOfWarEnabled(self.0, if bEnabled { 1 } else { 0 }) } }
    /// Turn on custom-defined XP values for hero level ups.  The table should be defined before switching this on.
    ///
    /// VScript: `CDOTABaseGameMode:SetUseCustomHeroLevels` (`server`)
    pub fn set_use_custom_hero_levels(self, bEnabled: bool) { unsafe { raw::dota_m_CDOTABaseGameMode_SetUseCustomHeroLevels(self.0, if bEnabled { 1 } else { 0 }) } }
    /// If set to true, use current rune spawn rules.  Either setting respects custom spawn intervals.
    ///
    /// VScript: `CDOTABaseGameMode:SetUseDefaultDOTARuneSpawnLogic` (`server`)
    pub fn set_use_default_dota_rune_spawn_logic(self, bEnabled: bool) { unsafe { raw::dota_m_CDOTABaseGameMode_SetUseDefaultDOTARuneSpawnLogic(self.0, if bEnabled { 1 } else { 0 }) } }
    /// Enables or disables turbo couriers.
    ///
    /// VScript: `CDOTABaseGameMode:SetUseTurboCouriers` (`server`)
    pub fn set_use_turbo_couriers(self, bEnabled: bool) { unsafe { raw::dota_m_CDOTABaseGameMode_SetUseTurboCouriers(self.0, if bEnabled { 1 } else { 0 }) } }
    /// Sets the time from game start during which water runes spawn.
    ///
    /// VScript: `CDOTABaseGameMode:SetWaterRuneLastSpawnTime` (`server`)
    pub fn set_water_rune_last_spawn_time(self, flValue: f32) { unsafe { raw::dota_m_CDOTABaseGameMode_SetWaterRuneLastSpawnTime(self.0, flValue) } }
    /// Set if weather effects are disabled.
    ///
    /// VScript: `CDOTABaseGameMode:SetWeatherEffectsDisabled` (`server`)
    pub fn set_weather_effects_disabled(self, bDisable: bool) { unsafe { raw::dota_m_CDOTABaseGameMode_SetWeatherEffectsDisabled(self.0, if bDisable { 1 } else { 0 }) } }
    /// Set xp rune spawn rate.
    ///
    /// VScript: `CDOTABaseGameMode:SetXPRuneSpawnInterval` (`server`)
    pub fn set_xp_rune_spawn_interval(self, flInterval: f32) { unsafe { raw::dota_m_CDOTABaseGameMode_SetXPRuneSpawnInterval(self.0, flInterval) } }
    /// VScript: `CDOTABaseGameMode:ShouldGiveFreeTPOnDeath` (`server`)
    pub fn should_give_free_tp_on_death(self) -> bool { unsafe { raw::dota_m_CDOTABaseGameMode_ShouldGiveFreeTPOnDeath(self.0) != 0 } }
    /// Get the hero ID given the hero name.
    ///
    /// VScript: `CDOTAGameManager:GetHeroIDByName` (`both`)
    pub fn get_hero_id_by_name(self, arg1: &str) -> i32 { unsafe { raw::dota_m_CDOTAGameManager_GetHeroIDByName(self.0, arg1.as_ptr(), arg1.len()) } }
    /// Spawn a bot player of the passed hero name, player name, and team.
    ///
    /// VScript: `CDOTAGameRules:AddBotPlayerWithEntityScript` (`server`)
    pub fn add_bot_player_with_entity_script(self, arg1: &str, arg2: &str, arg3: i32, arg4: &str, arg5: bool) -> Entity { Entity(unsafe { raw::dota_m_CDOTAGameRules_AddBotPlayerWithEntityScript(self.0, arg1.as_ptr(), arg1.len(), arg2.as_ptr(), arg2.len(), arg3, arg4.as_ptr(), arg4.len(), if arg5 { 1 } else { 0 }) }) }
    /// Event-only.
    ///
    /// VScript: `CDOTAGameRules:AddEventMetadataLeaderboardEntry` (`server`)
    pub fn add_event_metadata_leaderboard_entry(self, arg1: &str, arg2: i32, arg3: i32, arg4: i32, arg5: i32, arg6: i32, arg7: i32, arg8: i32, arg9: i32) -> bool { unsafe { raw::dota_m_CDOTAGameRules_AddEventMetadataLeaderboardEntry(self.0, arg1.as_ptr(), arg1.len(), arg2, arg3, arg4, arg5, arg6, arg7, arg8, arg9) != 0 } }
    /// Event-only.
    ///
    /// VScript: `CDOTAGameRules:AddEventMetadataLeaderboardEntryRawScore` (`server`)
    pub fn add_event_metadata_leaderboard_entry_raw_score(self, arg1: &str, arg2: i32, arg3: i32, arg4: i32, arg5: i32, arg6: i32, arg7: i32, arg8: i32) -> bool { unsafe { raw::dota_m_CDOTAGameRules_AddEventMetadataLeaderboardEntryRawScore(self.0, arg1.as_ptr(), arg1.len(), arg2, arg3, arg4, arg5, arg6, arg7, arg8) != 0 } }
    /// Add the hero ID to the hero blacklist if it is not already present.
    ///
    /// VScript: `CDOTAGameRules:AddHeroIDToBlacklist` (`server`)
    pub fn add_hero_id_to_blacklist(self, arg1: i32) { unsafe { raw::dota_m_CDOTAGameRules_AddHeroIDToBlacklist(self.0, arg1) } }
    /// Add the hero ID to the hero whitelist if it is not already present.
    ///
    /// VScript: `CDOTAGameRules:AddHeroIDToWhitelist` (`server`)
    pub fn add_hero_id_to_whitelist(self, arg1: i32) { unsafe { raw::dota_m_CDOTAGameRules_AddHeroIDToWhitelist(self.0, arg1) } }
    /// Add the hero to the hero blacklist if it is not already present.
    ///
    /// VScript: `CDOTAGameRules:AddHeroToBlacklist` (`server`)
    pub fn add_hero_to_blacklist(self, arg1: &str) { unsafe { raw::dota_m_CDOTAGameRules_AddHeroToBlacklist(self.0, arg1.as_ptr(), arg1.len()) } }
    /// Adds hero of given ID to available heroes of player of given ID.
    ///
    /// VScript: `CDOTAGameRules:AddHeroToPlayerAvailability` (`server`)
    pub fn add_hero_to_player_availability(self, arg1: i32, arg2: i32) { unsafe { raw::dota_m_CDOTAGameRules_AddHeroToPlayerAvailability(self.0, arg1, arg2) } }
    /// Add the hero to the hero whitelist if it is not already present.
    ///
    /// VScript: `CDOTAGameRules:AddHeroToWhitelist` (`server`)
    pub fn add_hero_to_whitelist(self, arg1: &str) { unsafe { raw::dota_m_CDOTAGameRules_AddHeroToWhitelist(self.0, arg1.as_ptr(), arg1.len()) } }
    /// Add an item to the whitelist.
    ///
    /// VScript: `CDOTAGameRules:AddItemToWhiteList` (`server`)
    pub fn add_item_to_white_list(self, arg1: &str) { unsafe { raw::dota_m_CDOTAGameRules_AddItemToWhiteList(self.0, arg1.as_ptr(), arg1.len()) } }
    /// Begin night stalker night.
    ///
    /// VScript: `CDOTAGameRules:BeginNightstalkerNight` (`server`)
    pub fn begin_nightstalker_night(self, arg1: f32) { unsafe { raw::dota_m_CDOTAGameRules_BeginNightstalkerNight(self.0, arg1) } }
    /// Begin temporary night.
    ///
    /// VScript: `CDOTAGameRules:BeginTemporaryNight` (`server`)
    pub fn begin_temporary_night(self, arg1: f32, arg2: i32) { unsafe { raw::dota_m_CDOTAGameRules_BeginTemporaryNight(self.0, arg1, arg2) } }
    /// Fills all the teams with bots if cheat mode is enabled.
    ///
    /// VScript: `CDOTAGameRules:BotPopulate` (`server`)
    pub fn bot_populate(self) { unsafe { raw::dota_m_CDOTAGameRules_BotPopulate(self.0) } }
    /// Clears the hero blacklist.
    ///
    /// VScript: `CDOTAGameRules:ClearHeroBlacklist` (`server`)
    pub fn clear_hero_blacklist(self) { unsafe { raw::dota_m_CDOTAGameRules_ClearHeroBlacklist(self.0) } }
    /// Clears the hero whitelist.
    ///
    /// VScript: `CDOTAGameRules:ClearHeroWhitelist` (`server`)
    pub fn clear_hero_whitelist(self) { unsafe { raw::dota_m_CDOTAGameRules_ClearHeroWhitelist(self.0) } }
    /// Clears available heroes of player of given ID.
    ///
    /// VScript: `CDOTAGameRules:ClearPlayerHeroAvailability` (`server`)
    pub fn clear_player_hero_availability(self, arg1: i32) { unsafe { raw::dota_m_CDOTAGameRules_ClearPlayerHeroAvailability(self.0, arg1) } }
    /// Clears the current river paint.
    ///
    /// VScript: `CDOTAGameRules:ClearRiverPaint` (`server`)
    pub fn clear_river_paint(self) { unsafe { raw::dota_m_CDOTAGameRules_ClearRiverPaint(self.0) } }
    /// Kills the ancient, etc.
    ///
    /// VScript: `CDOTAGameRules:Defeated` (`server`)
    pub fn defeated(self) { unsafe { raw::dota_m_CDOTAGameRules_Defeated(self.0) } }
    /// True when we have waited some time after end of the game and not received signout.
    ///
    /// VScript: `CDOTAGameRules:DidMatchSignoutTimeOut` (`server`)
    pub fn did_match_signout_time_out(self) -> bool { unsafe { raw::dota_m_CDOTAGameRules_DidMatchSignoutTimeOut(self.0) != 0 } }
    /// Enabled (true) or disable (false) auto launch for custom game setup.
    ///
    /// VScript: `CDOTAGameRules:EnableCustomGameSetupAutoLaunch` (`server`)
    pub fn enable_custom_game_setup_auto_launch(self, arg1: bool) { unsafe { raw::dota_m_CDOTAGameRules_EnableCustomGameSetupAutoLaunch(self.0, if arg1 { 1 } else { 0 }) } }
    /// Sends a minimap ping to all players on the team.
    ///
    /// VScript: `CDOTAGameRules:ExecuteTeamPing` (`server`)
    pub fn execute_team_ping(self, arg1: i32, arg2: f32, arg3: f32, arg4: Entity, arg5: i32) { unsafe { raw::dota_m_CDOTAGameRules_ExecuteTeamPing(self.0, arg1, arg2, arg3, arg4.0, arg5) } }
    /// Indicate that the custom game setup phase is complete, and advance to the game.
    ///
    /// VScript: `CDOTAGameRules:FinishCustomGameSetup` (`server`)
    pub fn finish_custom_game_setup(self) { unsafe { raw::dota_m_CDOTAGameRules_FinishCustomGameSetup(self.0) } }
    /// Spawn the next wave of creeps.
    ///
    /// VScript: `CDOTAGameRules:ForceCreepSpawn` (`server`)
    pub fn force_creep_spawn(self) { unsafe { raw::dota_m_CDOTAGameRules_ForceCreepSpawn(self.0) } }
    /// Transition game state to DOTA_GAMERULES_STATE_GAME_IN_PROGRESS.
    ///
    /// VScript: `CDOTAGameRules:ForceGameStart` (`server`)
    pub fn force_game_start(self) { unsafe { raw::dota_m_CDOTAGameRules_ForceGameStart(self.0) } }
    /// Get the announcer for a team.
    ///
    /// VScript: `CDOTAGameRules:GetAnnouncer` (`server`)
    pub fn get_announcer(self, arg1: i32) -> Entity { Entity(unsafe { raw::dota_m_CDOTAGameRules_GetAnnouncer(self.0, arg1) }) }
    /// Returns the difficulty level of the custom game mode.
    ///
    /// VScript: `CDOTAGameRules:GetCustomGameDifficulty` (`both`)
    pub fn get_custom_game_difficulty(self) -> i32 { unsafe { raw::dota_m_CDOTAGameRules_GetCustomGameDifficulty(self.0) } }
    /// Get whether a team is selectable during game setup.
    ///
    /// VScript: `CDOTAGameRules:GetCustomGameTeamMaxPlayers` (`server`)
    pub fn get_custom_game_team_max_players(self, arg1: i32) -> i32 { unsafe { raw::dota_m_CDOTAGameRules_GetCustomGameTeamMaxPlayers(self.0, arg1) } }
    /// Returns the actual DOTA in-game clock time.
    ///
    /// VScript: `CDOTAGameRules:GetDOTATime` (`both`)
    pub fn get_dota_time(self, arg1: bool, arg2: bool) -> f32 { unsafe { raw::dota_m_CDOTAGameRules_GetDOTATime(self.0, if arg1 { 1 } else { 0 }, if arg2 { 1 } else { 0 }) } }
    /// Returns difficulty level of the custom game mode.
    ///
    /// VScript: `CDOTAGameRules:GetDifficulty` (`both`)
    pub fn get_difficulty(self) -> i32 { unsafe { raw::dota_m_CDOTAGameRules_GetDifficulty(self.0) } }
    /// Gets the Xth dropped item.
    ///
    /// VScript: `CDOTAGameRules:GetDroppedItem` (`server`)
    pub fn get_dropped_item(self, arg1: i32) -> Entity { Entity(unsafe { raw::dota_m_CDOTAGameRules_GetDroppedItem(self.0, arg1) }) }
    /// Returns the number of seconds elapsed since the last frame was renderered. This time doesn't count up when the game is paused.
    ///
    /// VScript: `CDOTAGameRules:GetGameFrameTime` (`both`)
    pub fn get_game_frame_time(self) -> f32 { unsafe { raw::dota_m_CDOTAGameRules_GetGameFrameTime(self.0) } }
    /// Get the game mode entity.
    ///
    /// VScript: `CDOTAGameRules:GetGameModeEntity` (`server`)
    pub fn get_game_mode_entity(self) -> Entity { Entity(unsafe { raw::dota_m_CDOTAGameRules_GetGameModeEntity(self.0) }) }
    /// Returns the number of seconds elapsed since map start. This time doesn't count up when the game is paused.
    ///
    /// VScript: `CDOTAGameRules:GetGameTime` (`both`)
    pub fn get_game_time(self) -> f32 { unsafe { raw::dota_m_CDOTAGameRules_GetGameTime(self.0) } }
    /// Get the time it takes to add a new item to stock.
    ///
    /// VScript: `CDOTAGameRules:GetIetmStockDuration` (`both`)
    pub fn get_ietm_stock_duration(self, arg1: i32, arg2: &str, arg3: i32) -> f32 { unsafe { raw::dota_m_CDOTAGameRules_GetIetmStockDuration(self.0, arg1, arg2.as_ptr(), arg2.len(), arg3) } }
    /// Get the stock count of the item.
    ///
    /// VScript: `CDOTAGameRules:GetItemStockCount` (`both`)
    pub fn get_item_stock_count(self, arg1: i32, arg2: &str, arg3: i32) -> i32 { unsafe { raw::dota_m_CDOTAGameRules_GetItemStockCount(self.0, arg1, arg2.as_ptr(), arg2.len(), arg3) } }
    /// Get the time an item will be added to stock.
    ///
    /// VScript: `CDOTAGameRules:GetItemStockTime` (`both`)
    pub fn get_item_stock_time(self, arg1: i32, arg2: &str, arg3: i32) -> f32 { unsafe { raw::dota_m_CDOTAGameRules_GetItemStockTime(self.0, arg1, arg2.as_ptr(), arg2.len(), arg3) } }
    /// Have we received the post match signout message that includes reward information.
    ///
    /// VScript: `CDOTAGameRules:GetMatchSignoutComplete` (`server`)
    pub fn get_match_signout_complete(self) -> bool { unsafe { raw::dota_m_CDOTAGameRules_GetMatchSignoutComplete(self.0) != 0 } }
    /// Gets the extra offset to initial neutral creep spawn delay.
    ///
    /// VScript: `CDOTAGameRules:GetNeutralInitialSpawnOffset` (`both`)
    pub fn get_neutral_initial_spawn_offset(self) -> f32 { unsafe { raw::dota_m_CDOTAGameRules_GetNeutralInitialSpawnOffset(self.0) } }
    /// Gets next bounty rune spawn time.
    ///
    /// VScript: `CDOTAGameRules:GetNextBountyRuneSpawnTime` (`server`)
    pub fn get_next_bounty_rune_spawn_time(self) -> f32 { unsafe { raw::dota_m_CDOTAGameRules_GetNextBountyRuneSpawnTime(self.0) } }
    /// Gets next rune spawn time.
    ///
    /// VScript: `CDOTAGameRules:GetNextRuneSpawnTime` (`server`)
    pub fn get_next_rune_spawn_time(self) -> f32 { unsafe { raw::dota_m_CDOTAGameRules_GetNextRuneSpawnTime(self.0) } }
    /// For New Bloom, get total damage taken by the Nian / Year Beast.
    ///
    /// VScript: `CDOTAGameRules:GetNianTotalDamageTaken` (`server`)
    pub fn get_nian_total_damage_taken(self) -> i32 { unsafe { raw::dota_m_CDOTAGameRules_GetNianTotalDamageTaken(self.0) } }
    /// Get time remaining between state changes.
    ///
    /// VScript: `CDOTAGameRules:GetStateTransitionTime` (`server`)
    pub fn get_state_transition_time(self) -> f32 { unsafe { raw::dota_m_CDOTAGameRules_GetStateTransitionTime(self.0) } }
    /// Get the time of day.
    ///
    /// VScript: `CDOTAGameRules:GetTimeOfDay` (`server`)
    pub fn get_time_of_day(self) -> f32 { unsafe { raw::dota_m_CDOTAGameRules_GetTimeOfDay(self.0) } }
    /// Get Weather Wind Direction Vector.
    ///
    /// VScript: `CDOTAGameRules:GetWeatherWindDirection` (`both`)
    pub fn get_weather_wind_direction(self) -> Vec3 { let mut out = [0.0f32; 3]; unsafe { raw::dota_m_CDOTAGameRules_GetWeatherWindDirection(self.0, out.as_mut_ptr()) }; Vec3::new(out[0], out[1], out[2]) }
    /// Increase an item's stock count, clamped to item max.
    ///
    /// VScript: `CDOTAGameRules:IncreaseItemStock` (`server`)
    pub fn increase_item_stock(self, arg1: i32, arg2: &str, arg3: i32, arg4: i32) { unsafe { raw::dota_m_CDOTAGameRules_IncreaseItemStock(self.0, arg1, arg2.as_ptr(), arg2.len(), arg3, arg4) } }
    /// Are cheats enabled on the server.
    ///
    /// VScript: `CDOTAGameRules:IsCheatMode` (`both`)
    pub fn is_cheat_mode(self) -> bool { unsafe { raw::dota_m_CDOTAGameRules_IsCheatMode(self.0) != 0 } }
    /// Is it day time?
    ///
    /// VScript: `CDOTAGameRules:IsDaytime` (`server`)
    pub fn is_daytime(self) -> bool { unsafe { raw::dota_m_CDOTAGameRules_IsDaytime(self.0) != 0 } }
    /// VScript: `CDOTAGameRules:IsDev` (`both`)
    pub fn is_dev(self) -> bool { unsafe { raw::dota_m_CDOTAGameRules_IsDev(self.0) != 0 } }
    /// Returns whether the game is paused.
    ///
    /// VScript: `CDOTAGameRules:IsGamePaused` (`server`)
    pub fn is_game_paused(self) -> bool { unsafe { raw::dota_m_CDOTAGameRules_IsGamePaused(self.0) != 0 } }
    /// Is the hero not blacklisted, and is it either whitelisted or the whitelist is empty?
    ///
    /// VScript: `CDOTAGameRules:IsHeroEnabledViaLists` (`both`)
    pub fn is_hero_enabled_via_lists(self, arg1: &str) -> bool { unsafe { raw::dota_m_CDOTAGameRules_IsHeroEnabledViaLists(self.0, arg1.as_ptr(), arg1.len()) != 0 } }
    /// Returns whether hero respawn is enabled.
    ///
    /// VScript: `CDOTAGameRules:IsHeroRespawnEnabled` (`server`)
    pub fn is_hero_respawn_enabled(self) -> bool { unsafe { raw::dota_m_CDOTAGameRules_IsHeroRespawnEnabled(self.0) != 0 } }
    /// Are we in the ban phase of hero pick?
    ///
    /// VScript: `CDOTAGameRules:IsInBanPhase` (`server`)
    pub fn is_in_ban_phase(self) -> bool { unsafe { raw::dota_m_CDOTAGameRules_IsInBanPhase(self.0) != 0 } }
    /// Query an item in the whitelist.
    ///
    /// VScript: `CDOTAGameRules:IsItemInWhiteList` (`server`)
    pub fn is_item_in_white_list(self, arg1: &str) -> bool { unsafe { raw::dota_m_CDOTAGameRules_IsItemInWhiteList(self.0, arg1.as_ptr(), arg1.len()) != 0 } }
    /// Is it night stalker night-time?
    ///
    /// VScript: `CDOTAGameRules:IsNightstalkerNight` (`server`)
    pub fn is_nightstalker_night(self) -> bool { unsafe { raw::dota_m_CDOTAGameRules_IsNightstalkerNight(self.0) != 0 } }
    /// Returns whether Dota Plus ability suggestions are enabled or disabled.
    ///
    /// VScript: `CDOTAGameRules:IsSuggestAbilitiesEnabled` (`server`)
    pub fn is_suggest_abilities_enabled(self) -> bool { unsafe { raw::dota_m_CDOTAGameRules_IsSuggestAbilitiesEnabled(self.0) != 0 } }
    /// Returns whether Dota Plus item suggestions are enabled or disabled.
    ///
    /// VScript: `CDOTAGameRules:IsSuggestItemsEnabled` (`server`)
    pub fn is_suggest_items_enabled(self) -> bool { unsafe { raw::dota_m_CDOTAGameRules_IsSuggestItemsEnabled(self.0) != 0 } }
    /// Is it temporarily night-time?
    ///
    /// VScript: `CDOTAGameRules:IsTemporaryNight` (`server`)
    pub fn is_temporary_night(self) -> bool { unsafe { raw::dota_m_CDOTAGameRules_IsTemporaryNight(self.0) != 0 } }
    /// Lock (true) or unlock (false) team assignemnt. If team assignment is locked players cannot change teams.
    ///
    /// VScript: `CDOTAGameRules:LockCustomGameSetupTeamAssignment` (`server`)
    pub fn lock_custom_game_setup_team_assignment(self, arg1: bool) { unsafe { raw::dota_m_CDOTAGameRules_LockCustomGameSetupTeamAssignment(self.0, if arg1 { 1 } else { 0 }) } }
    /// Makes the specified team lose.
    ///
    /// VScript: `CDOTAGameRules:MakeTeamLose` (`server`)
    pub fn make_team_lose(self, arg1: i32) { unsafe { raw::dota_m_CDOTAGameRules_MakeTeamLose(self.0, arg1) } }
    /// Returns the number of items currently dropped on the ground.
    ///
    /// VScript: `CDOTAGameRules:NumDroppedItems` (`server`)
    pub fn num_dropped_items(self) -> i32 { unsafe { raw::dota_m_CDOTAGameRules_NumDroppedItems(self.0) } }
    /// Whether a player has custom game host privileges (shuffle teams, etc.).
    ///
    /// VScript: `CDOTAGameRules:PlayerHasCustomGameHostPrivileges` (`server`)
    pub fn player_has_custom_game_host_privileges(self, arg1: Entity) -> bool { unsafe { raw::dota_m_CDOTAGameRules_PlayerHasCustomGameHostPrivileges(self.0, arg1.0) != 0 } }
    /// Updates custom hero, unit and ability KeyValues in memory with the latest values from disk.
    ///
    /// VScript: `CDOTAGameRules:Playtesting_UpdateAddOnKeyValues` (`server`)
    pub fn playtesting_update_add_on_key_values(self) { unsafe { raw::dota_m_CDOTAGameRules_Playtesting_UpdateAddOnKeyValues(self.0) } }
    /// Prepare Dota lane style spawners with a given interval.
    ///
    /// VScript: `CDOTAGameRules:PrepareSpawners` (`server`)
    pub fn prepare_spawners(self, arg1: f32) { unsafe { raw::dota_m_CDOTAGameRules_PrepareSpawners(self.0, arg1) } }
    /// Removes a fake client.
    ///
    /// VScript: `CDOTAGameRules:RemoveFakeClient` (`server`)
    pub fn remove_fake_client(self, arg1: i32) { unsafe { raw::dota_m_CDOTAGameRules_RemoveFakeClient(self.0, arg1) } }
    /// Remove the hero from the hero blacklist if present.
    ///
    /// VScript: `CDOTAGameRules:RemoveHeroFromBlacklist` (`server`)
    pub fn remove_hero_from_blacklist(self, arg1: &str) { unsafe { raw::dota_m_CDOTAGameRules_RemoveHeroFromBlacklist(self.0, arg1.as_ptr(), arg1.len()) } }
    /// Remove the hero from the hero whitelist if present.
    ///
    /// VScript: `CDOTAGameRules:RemoveHeroFromWhitelist` (`server`)
    pub fn remove_hero_from_whitelist(self, arg1: &str) { unsafe { raw::dota_m_CDOTAGameRules_RemoveHeroFromWhitelist(self.0, arg1.as_ptr(), arg1.len()) } }
    /// Remove the hero ID from the hero blacklist if present.
    ///
    /// VScript: `CDOTAGameRules:RemoveHeroIDFromBlacklist` (`server`)
    pub fn remove_hero_id_from_blacklist(self, arg1: i32) { unsafe { raw::dota_m_CDOTAGameRules_RemoveHeroIDFromBlacklist(self.0, arg1) } }
    /// Remove the hero ID from the hero whitelist if present.
    ///
    /// VScript: `CDOTAGameRules:RemoveHeroIDFromWhitelist` (`server`)
    pub fn remove_hero_id_from_whitelist(self, arg1: i32) { unsafe { raw::dota_m_CDOTAGameRules_RemoveHeroIDFromWhitelist(self.0, arg1) } }
    /// Remove an item from the whitelist.
    ///
    /// VScript: `CDOTAGameRules:RemoveItemFromWhiteList` (`server`)
    pub fn remove_item_from_white_list(self, arg1: &str) { unsafe { raw::dota_m_CDOTAGameRules_RemoveItemFromWhiteList(self.0, arg1.as_ptr(), arg1.len()) } }
    /// Restart after killing the ancient, etc.
    ///
    /// VScript: `CDOTAGameRules:ResetDefeated` (`server`)
    pub fn reset_defeated(self) { unsafe { raw::dota_m_CDOTAGameRules_ResetDefeated(self.0) } }
    /// Restart gametime from 0.
    ///
    /// VScript: `CDOTAGameRules:ResetGameTime` (`server`)
    pub fn reset_game_time(self) { unsafe { raw::dota_m_CDOTAGameRules_ResetGameTime(self.0) } }
    /// Resets the player of a given ID.
    ///
    /// VScript: `CDOTAGameRules:ResetPlayer` (`server`)
    pub fn reset_player(self, arg1: i32) { unsafe { raw::dota_m_CDOTAGameRules_ResetPlayer(self.0, arg1) } }
    /// Restart at custom game setup.
    ///
    /// VScript: `CDOTAGameRules:ResetToCustomGameSetup` (`server`)
    pub fn reset_to_custom_game_setup(self) { unsafe { raw::dota_m_CDOTAGameRules_ResetToCustomGameSetup(self.0) } }
    /// Restart the game at hero selection.
    ///
    /// VScript: `CDOTAGameRules:ResetToHeroSelection` (`server`)
    pub fn reset_to_hero_selection(self) { unsafe { raw::dota_m_CDOTAGameRules_ResetToHeroSelection(self.0) } }
    /// Sends a message on behalf of a player.
    ///
    /// VScript: `CDOTAGameRules:SendCustomMessage` (`server`)
    pub fn send_custom_message(self, arg1: &str, arg2: i32, arg3: i32) { unsafe { raw::dota_m_CDOTAGameRules_SendCustomMessage(self.0, arg1.as_ptr(), arg1.len(), arg2, arg3) } }
    /// Sends a message on behalf of a player to the specified team.
    ///
    /// VScript: `CDOTAGameRules:SendCustomMessageToTeam` (`server`)
    pub fn send_custom_message_to_team(self, arg1: &str, arg2: i32, arg3: i32, arg4: i32) { unsafe { raw::dota_m_CDOTAGameRules_SendCustomMessageToTeam(self.0, arg1.as_ptr(), arg1.len(), arg2, arg3, arg4) } }
    /// Allow Outposts granting XP.
    ///
    /// VScript: `CDOTAGameRules:SetAllowOutpostBonuses` (`server`)
    pub fn set_allow_outpost_bonuses(self, arg1: bool) { unsafe { raw::dota_m_CDOTAGameRules_SetAllowOutpostBonuses(self.0, if arg1 { 1 } else { 0 }) } }
    /// Scale the creep icons on the minimap.
    ///
    /// VScript: `CDOTAGameRules:SetCreepMinimapIconScale` (`server`)
    pub fn set_creep_minimap_icon_scale(self, arg1: f32) { unsafe { raw::dota_m_CDOTAGameRules_SetCreepMinimapIconScale(self.0, arg1) } }
    /// Sets whether the regular Dota creeps spawn.
    ///
    /// VScript: `CDOTAGameRules:SetCreepSpawningEnabled` (`server`)
    pub fn set_creep_spawning_enabled(self, arg1: bool) { unsafe { raw::dota_m_CDOTAGameRules_SetCreepSpawningEnabled(self.0, if arg1 { 1 } else { 0 }) } }
    /// Sets a callback to handle saving custom game account records (callback is passed a Player ID and should return a flat simple table).
    ///
    /// VScript: `CDOTAGameRules:SetCustomGameAccountRecordSaveFunction` (`server`)
    pub fn set_custom_game_account_record_save_function(self, arg1: Entity, arg2: Entity) { unsafe { raw::dota_m_CDOTAGameRules_SetCustomGameAccountRecordSaveFunction(self.0, arg1.0, arg2.0) } }
    /// Sets a flag to enable/disable the default music handling code for custom games.
    ///
    /// VScript: `CDOTAGameRules:SetCustomGameAllowBattleMusic` (`server`)
    pub fn set_custom_game_allow_battle_music(self, arg1: bool) { unsafe { raw::dota_m_CDOTAGameRules_SetCustomGameAllowBattleMusic(self.0, if arg1 { 1 } else { 0 }) } }
    /// Sets a flag to enable/disable the default music handling code for custom games.
    ///
    /// VScript: `CDOTAGameRules:SetCustomGameAllowHeroPickMusic` (`server`)
    pub fn set_custom_game_allow_hero_pick_music(self, arg1: bool) { unsafe { raw::dota_m_CDOTAGameRules_SetCustomGameAllowHeroPickMusic(self.0, if arg1 { 1 } else { 0 }) } }
    /// Sets a flag to enable/disable the default music handling code for custom games.
    ///
    /// VScript: `CDOTAGameRules:SetCustomGameAllowMusicAtGameStart` (`server`)
    pub fn set_custom_game_allow_music_at_game_start(self, arg1: bool) { unsafe { raw::dota_m_CDOTAGameRules_SetCustomGameAllowMusicAtGameStart(self.0, if arg1 { 1 } else { 0 }) } }
    /// Sets a flag to enable/disable the casting secondary abilities from units other than the player's own hero.
    ///
    /// VScript: `CDOTAGameRules:SetCustomGameAllowSecondaryAbilitiesOnOtherUnits` (`server`)
    pub fn set_custom_game_allow_secondary_abilities_on_other_units(self, arg1: bool) { unsafe { raw::dota_m_CDOTAGameRules_SetCustomGameAllowSecondaryAbilitiesOnOtherUnits(self.0, if arg1 { 1 } else { 0 }) } }
    /// Set number of hero bans each team gets.
    ///
    /// VScript: `CDOTAGameRules:SetCustomGameBansPerTeam` (`server`)
    pub fn set_custom_game_bans_per_team(self, arg1: i32) { unsafe { raw::dota_m_CDOTAGameRules_SetCustomGameBansPerTeam(self.0, arg1) } }
    /// Set the difficulty level of the custom game mode.
    ///
    /// VScript: `CDOTAGameRules:SetCustomGameDifficulty` (`server`)
    pub fn set_custom_game_difficulty(self, arg1: i32) { unsafe { raw::dota_m_CDOTAGameRules_SetCustomGameDifficulty(self.0, arg1) } }
    /// Sets the game end delay.
    ///
    /// VScript: `CDOTAGameRules:SetCustomGameEndDelay` (`server`)
    pub fn set_custom_game_end_delay(self, arg1: f32) { unsafe { raw::dota_m_CDOTAGameRules_SetCustomGameEndDelay(self.0, arg1) } }
    /// Set the amount of time to wait for auto launch.
    ///
    /// VScript: `CDOTAGameRules:SetCustomGameSetupAutoLaunchDelay` (`server`)
    pub fn set_custom_game_setup_auto_launch_delay(self, arg1: f32) { unsafe { raw::dota_m_CDOTAGameRules_SetCustomGameSetupAutoLaunchDelay(self.0, arg1) } }
    /// Set the amount of remaining time, in seconds, for custom game setup. 0 = finish immediately, -1 = wait forever.
    ///
    /// VScript: `CDOTAGameRules:SetCustomGameSetupRemainingTime` (`server`)
    pub fn set_custom_game_setup_remaining_time(self, arg1: f32) { unsafe { raw::dota_m_CDOTAGameRules_SetCustomGameSetupRemainingTime(self.0, arg1) } }
    /// Setup (pre-gameplay) phase timeout. 0 = instant, -1 = forever (until FinishCustomGameSetup is called).
    ///
    /// VScript: `CDOTAGameRules:SetCustomGameSetupTimeout` (`server`)
    pub fn set_custom_game_setup_timeout(self, until_FinishCustomGameSetup_is_called: f32) { unsafe { raw::dota_m_CDOTAGameRules_SetCustomGameSetupTimeout(self.0, until_FinishCustomGameSetup_is_called) } }
    /// Set whether a team is selectable during game setup.
    ///
    /// VScript: `CDOTAGameRules:SetCustomGameTeamMaxPlayers` (`server`)
    pub fn set_custom_game_team_max_players(self, arg1: i32, arg2: i32) { unsafe { raw::dota_m_CDOTAGameRules_SetCustomGameTeamMaxPlayers(self.0, arg1, arg2) } }
    /// Sets the victory message.
    ///
    /// VScript: `CDOTAGameRules:SetCustomVictoryMessage` (`server`)
    pub fn set_custom_victory_message(self, arg1: &str) { unsafe { raw::dota_m_CDOTAGameRules_SetCustomVictoryMessage(self.0, arg1.as_ptr(), arg1.len()) } }
    /// Sets the victory message duration.
    ///
    /// VScript: `CDOTAGameRules:SetCustomVictoryMessageDuration` (`server`)
    pub fn set_custom_victory_message_duration(self, arg1: f32) { unsafe { raw::dota_m_CDOTAGameRules_SetCustomVictoryMessageDuration(self.0, arg1) } }
    /// Allow alternate hero grids to be used (DOTA+, etc).  True by default.
    ///
    /// VScript: `CDOTAGameRules:SetEnableAlternateHeroGrids` (`server`)
    pub fn set_enable_alternate_hero_grids(self, arg1: bool) { unsafe { raw::dota_m_CDOTAGameRules_SetEnableAlternateHeroGrids(self.0, if arg1 { 1 } else { 0 }) } }
    /// Event-only.
    ///
    /// VScript: `CDOTAGameRules:SetEventMetadataCustomTable` (`server`)
    pub fn set_event_metadata_custom_table(self, table_hMetadataTable: Entity) -> bool { unsafe { raw::dota_m_CDOTAGameRules_SetEventMetadataCustomTable(self.0, table_hMetadataTable.0) != 0 } }
    /// Event-only.
    ///
    /// VScript: `CDOTAGameRules:SetEventSignoutCustomTable` (`server`)
    pub fn set_event_signout_custom_table(self, table_hMetadataTable: Entity) -> bool { unsafe { raw::dota_m_CDOTAGameRules_SetEventSignoutCustomTable(self.0, table_hMetadataTable.0) != 0 } }
    /// Sets whether to filter more gold events than normal.
    ///
    /// VScript: `CDOTAGameRules:SetFilterMoreGold` (`server`)
    pub fn set_filter_more_gold(self, arg1: bool) { unsafe { raw::dota_m_CDOTAGameRules_SetFilterMoreGold(self.0, if arg1 { 1 } else { 0 }) } }
    /// Sets whether First Blood has been triggered.
    ///
    /// VScript: `CDOTAGameRules:SetFirstBloodActive` (`server`)
    pub fn set_first_blood_active(self, arg1: bool) { unsafe { raw::dota_m_CDOTAGameRules_SetFirstBloodActive(self.0, if arg1 { 1 } else { 0 }) } }
    /// Makes the specified team win.
    ///
    /// VScript: `CDOTAGameRules:SetGameWinner` (`server`)
    pub fn set_game_winner(self, arg1: i32) { unsafe { raw::dota_m_CDOTAGameRules_SetGameWinner(self.0, arg1) } }
    /// Set Glyph cooldown for team.
    ///
    /// VScript: `CDOTAGameRules:SetGlyphCooldown` (`server`)
    pub fn set_glyph_cooldown(self, arg1: i32, arg2: f32) { unsafe { raw::dota_m_CDOTAGameRules_SetGlyphCooldown(self.0, arg1, arg2) } }
    /// Set the auto gold increase per timed interval.
    ///
    /// VScript: `CDOTAGameRules:SetGoldPerTick` (`server`)
    pub fn set_gold_per_tick(self, arg1: i32) { unsafe { raw::dota_m_CDOTAGameRules_SetGoldPerTick(self.0, arg1) } }
    /// Set the time interval between auto gold increases.
    ///
    /// VScript: `CDOTAGameRules:SetGoldTickTime` (`server`)
    pub fn set_gold_tick_time(self, arg1: f32) { unsafe { raw::dota_m_CDOTAGameRules_SetGoldTickTime(self.0, arg1) } }
    /// Scale the hero minimap icons on the minimap.
    ///
    /// VScript: `CDOTAGameRules:SetHeroMinimapIconScale` (`server`)
    pub fn set_hero_minimap_icon_scale(self, arg1: f32) { unsafe { raw::dota_m_CDOTAGameRules_SetHeroMinimapIconScale(self.0, arg1) } }
    /// Control if the normal DOTA hero respawn rules apply.
    ///
    /// VScript: `CDOTAGameRules:SetHeroRespawnEnabled` (`server`)
    pub fn set_hero_respawn_enabled(self, arg1: bool) { unsafe { raw::dota_m_CDOTAGameRules_SetHeroRespawnEnabled(self.0, if arg1 { 1 } else { 0 }) } }
    /// Sets amount of penalty time before randoming a hero.
    ///
    /// VScript: `CDOTAGameRules:SetHeroSelectPenaltyTime` (`server`)
    pub fn set_hero_select_penalty_time(self, arg1: f32) { unsafe { raw::dota_m_CDOTAGameRules_SetHeroSelectPenaltyTime(self.0, arg1) } }
    /// Sets the amount of time players have to pick their hero.
    ///
    /// VScript: `CDOTAGameRules:SetHeroSelectionTime` (`server`)
    pub fn set_hero_selection_time(self, arg1: f32) { unsafe { raw::dota_m_CDOTAGameRules_SetHeroSelectionTime(self.0, arg1) } }
    /// Should blacklisted heroes be hidden, or just dimmed, in hero picking?
    ///
    /// VScript: `CDOTAGameRules:SetHideBlacklistedHeroes` (`server`)
    pub fn set_hide_blacklisted_heroes(self, arg1: bool) { unsafe { raw::dota_m_CDOTAGameRules_SetHideBlacklistedHeroes(self.0, if arg1 { 1 } else { 0 }) } }
    /// Sets whether the multikill, streak, and first-blood banners appear at the top of the screen.
    ///
    /// VScript: `CDOTAGameRules:SetHideKillMessageHeaders` (`server`)
    pub fn set_hide_kill_message_headers(self, arg1: bool) { unsafe { raw::dota_m_CDOTAGameRules_SetHideKillMessageHeaders(self.0, if arg1 { 1 } else { 0 }) } }
    /// Set whether custom and event games should ignore Lobby teams when assigning players to teams. Defaults to true.
    ///
    /// VScript: `CDOTAGameRules:SetIgnoreLobbyTeamsInCustomGame` (`server`)
    pub fn set_ignore_lobby_teams_in_custom_game(self, arg1: bool) { unsafe { raw::dota_m_CDOTAGameRules_SetIgnoreLobbyTeamsInCustomGame(self.0, if arg1 { 1 } else { 0 }) } }
    /// Set the stock count of the item.
    ///
    /// VScript: `CDOTAGameRules:SetItemStockCount` (`server`)
    pub fn set_item_stock_count(self, arg1: i32, arg2: i32, arg3: &str, arg4: i32) { unsafe { raw::dota_m_CDOTAGameRules_SetItemStockCount(self.0, arg1, arg2, arg3.as_ptr(), arg3.len(), arg4) } }
    /// Sets the extra offset to initial neutral creep spawn delay.
    ///
    /// VScript: `CDOTAGameRules:SetNeutralInitialSpawnOffset` (`server`)
    pub fn set_neutral_initial_spawn_offset(self, arg1: f32) { unsafe { raw::dota_m_CDOTAGameRules_SetNeutralInitialSpawnOffset(self.0, arg1) } }
    /// Sets next bounty rune spawn time.
    ///
    /// VScript: `CDOTAGameRules:SetNextBountyRuneSpawnTime` (`server`)
    pub fn set_next_bounty_rune_spawn_time(self, arg1: f32) { unsafe { raw::dota_m_CDOTAGameRules_SetNextBountyRuneSpawnTime(self.0, arg1) } }
    /// Sets next rune spawn time.
    ///
    /// VScript: `CDOTAGameRules:SetNextRuneSpawnTime` (`server`)
    pub fn set_next_rune_spawn_time(self, arg1: f32) { unsafe { raw::dota_m_CDOTAGameRules_SetNextRuneSpawnTime(self.0, arg1) } }
    /// Show this unit's health on the overlay health bar.
    ///
    /// VScript: `CDOTAGameRules:SetOverlayHealthBarUnit` (`server`)
    pub fn set_overlay_health_bar_unit(self, arg1: Entity, arg2: i32) { unsafe { raw::dota_m_CDOTAGameRules_SetOverlayHealthBarUnit(self.0, arg1.0, arg2) } }
    /// Set columns to show in post game.
    ///
    /// VScript: `CDOTAGameRules:SetPostGameColumns` (`server`)
    pub fn set_post_game_columns(self, arg1: Entity) -> bool { unsafe { raw::dota_m_CDOTAGameRules_SetPostGameColumns(self.0, arg1.0) != 0 } }
    /// Configure post game to be single or double column layout.
    ///
    /// VScript: `CDOTAGameRules:SetPostGameLayout` (`server`)
    pub fn set_post_game_layout(self, arg1: i32) { unsafe { raw::dota_m_CDOTAGameRules_SetPostGameLayout(self.0, arg1) } }
    /// Set score value for each team. First element is for DOTA_TEAM_GOODGUYS.
    ///
    /// VScript: `CDOTAGameRules:SetPostGameTeamScores` (`server`)
    pub fn set_post_game_team_scores(self, arg1: Entity) -> bool { unsafe { raw::dota_m_CDOTAGameRules_SetPostGameTeamScores(self.0, arg1.0) != 0 } }
    /// Sets the amount of time players have between the game ending and the server disconnecting them.
    ///
    /// VScript: `CDOTAGameRules:SetPostGameTime` (`server`)
    pub fn set_post_game_time(self, arg1: f32) { unsafe { raw::dota_m_CDOTAGameRules_SetPostGameTime(self.0, arg1) } }
    /// Sets the amount of time players have between picking their hero and game start.
    ///
    /// VScript: `CDOTAGameRules:SetPreGameTime` (`server`)
    pub fn set_pre_game_time(self, arg1: f32) { unsafe { raw::dota_m_CDOTAGameRules_SetPreGameTime(self.0, arg1) } }
    /// Paints the river for a duration.
    ///
    /// VScript: `CDOTAGameRules:SetRiverPaint` (`server`)
    pub fn set_river_paint(self, arg1: i32, arg2: f32) { unsafe { raw::dota_m_CDOTAGameRules_SetRiverPaint(self.0, arg1, arg2) } }
    /// Scale the rune icons on the minimap.
    ///
    /// VScript: `CDOTAGameRules:SetRuneMinimapIconScale` (`server`)
    pub fn set_rune_minimap_icon_scale(self, arg1: f32) { unsafe { raw::dota_m_CDOTAGameRules_SetRuneMinimapIconScale(self.0, arg1) } }
    /// Sets the amount of time between rune spawns.
    ///
    /// VScript: `CDOTAGameRules:SetRuneSpawnTime` (`server`)
    pub fn set_rune_spawn_time(self, arg1: f32) { unsafe { raw::dota_m_CDOTAGameRules_SetRuneSpawnTime(self.0, arg1) } }
    /// Mark this game as safe to leave.
    ///
    /// VScript: `CDOTAGameRules:SetSafeToLeave` (`server`)
    pub fn set_safe_to_leave(self, arg1: bool) { unsafe { raw::dota_m_CDOTAGameRules_SetSafeToLeave(self.0, if arg1 { 1 } else { 0 }) } }
    /// When true, players can repeatedly pick the same hero.
    ///
    /// VScript: `CDOTAGameRules:SetSameHeroSelectionEnabled` (`server`)
    pub fn set_same_hero_selection_enabled(self, arg1: bool) { unsafe { raw::dota_m_CDOTAGameRules_SetSameHeroSelectionEnabled(self.0, if arg1 { 1 } else { 0 }) } }
    /// Sets the amount of time players have between the strategy phase and entering the pre-game phase.
    ///
    /// VScript: `CDOTAGameRules:SetShowcaseTime` (`server`)
    pub fn set_showcase_time(self, arg1: f32) { unsafe { raw::dota_m_CDOTAGameRules_SetShowcaseTime(self.0, arg1) } }
    /// Set whether to speak a Spawn concept instead of a Respawn concept on respawn.
    ///
    /// VScript: `CDOTAGameRules:SetSpeechUseSpawnInsteadOfRespawnConcept` (`server`)
    pub fn set_speech_use_spawn_instead_of_respawn_concept(self, arg1: bool) { unsafe { raw::dota_m_CDOTAGameRules_SetSpeechUseSpawnInsteadOfRespawnConcept(self.0, if arg1 { 1 } else { 0 }) } }
    /// Set the starting gold amount.
    ///
    /// VScript: `CDOTAGameRules:SetStartingGold` (`server`)
    pub fn set_starting_gold(self, arg1: i32) { unsafe { raw::dota_m_CDOTAGameRules_SetStartingGold(self.0, arg1) } }
    /// Sets the amount of time players have between the hero selection and entering the showcase phase.
    ///
    /// VScript: `CDOTAGameRules:SetStrategyTime` (`server`)
    pub fn set_strategy_time(self, arg1: f32) { unsafe { raw::dota_m_CDOTAGameRules_SetStrategyTime(self.0, arg1) } }
    /// Sets Dota Plus ability suggestions enabled or disabled.
    ///
    /// VScript: `CDOTAGameRules:SetSuggestAbilitiesEnabled` (`server`)
    pub fn set_suggest_abilities_enabled(self, arg1: bool) { unsafe { raw::dota_m_CDOTAGameRules_SetSuggestAbilitiesEnabled(self.0, if arg1 { 1 } else { 0 }) } }
    /// Sets Dota Plus ability item enabled or disabled.
    ///
    /// VScript: `CDOTAGameRules:SetSuggestItemsEnabled` (`server`)
    pub fn set_suggest_items_enabled(self, arg1: bool) { unsafe { raw::dota_m_CDOTAGameRules_SetSuggestItemsEnabled(self.0, if arg1 { 1 } else { 0 }) } }
    /// Set the time of day.
    ///
    /// VScript: `CDOTAGameRules:SetTimeOfDay` (`server`)
    pub fn set_time_of_day(self, arg1: f32) { unsafe { raw::dota_m_CDOTAGameRules_SetTimeOfDay(self.0, arg1) } }
    /// Sets the tree regrow time in seconds.
    ///
    /// VScript: `CDOTAGameRules:SetTreeRegrowTime` (`server`)
    pub fn set_tree_regrow_time(self, arg1: f32) { unsafe { raw::dota_m_CDOTAGameRules_SetTreeRegrowTime(self.0, arg1) } }
    /// Heroes will use the basic NPC functionality for determining their bounty, rather than DOTA specific formulas.
    ///
    /// VScript: `CDOTAGameRules:SetUseBaseGoldBountyOnHeroes` (`server`)
    pub fn set_use_base_gold_bounty_on_heroes(self, arg1: bool) { unsafe { raw::dota_m_CDOTAGameRules_SetUseBaseGoldBountyOnHeroes(self.0, if arg1 { 1 } else { 0 }) } }
    /// Allows heroes in the map to give a specific amount of XP (this value must be set).
    ///
    /// VScript: `CDOTAGameRules:SetUseCustomHeroXPValues` (`server`)
    pub fn set_use_custom_hero_xp_values(self, arg1: bool) { unsafe { raw::dota_m_CDOTAGameRules_SetUseCustomHeroXPValues(self.0, if arg1 { 1 } else { 0 }) } }
    /// When true, all items are available at as long as any shop is in range.
    ///
    /// VScript: `CDOTAGameRules:SetUseUniversalShopMode` (`server`)
    pub fn set_use_universal_shop_mode(self, arg1: bool) { unsafe { raw::dota_m_CDOTAGameRules_SetUseUniversalShopMode(self.0, if arg1 { 1 } else { 0 }) } }
    /// Set Weather Wind Direction Vector.
    ///
    /// VScript: `CDOTAGameRules:SetWeatherWindDirection` (`server`)
    pub fn set_weather_wind_direction(self, arg1: Vec3) { unsafe { raw::dota_m_CDOTAGameRules_SetWeatherWindDirection(self.0, arg1.x, arg1.y, arg1.z) } }
    /// Item whitelist functionality enable/disable.
    ///
    /// VScript: `CDOTAGameRules:SetWhiteListEnabled` (`server`)
    pub fn set_white_list_enabled(self, arg1: bool) { unsafe { raw::dota_m_CDOTAGameRules_SetWhiteListEnabled(self.0, if arg1 { 1 } else { 0 }) } }
    /// Are blacklisted heroes hidden, or just dimmed, in hero picking?
    ///
    /// VScript: `CDOTAGameRules:ShouldHideBlacklistedHeroes` (`both`)
    pub fn should_hide_blacklisted_heroes(self) -> bool { unsafe { raw::dota_m_CDOTAGameRules_ShouldHideBlacklistedHeroes(self.0) != 0 } }
    /// Spawn and release the next creep wave from Dota lane style spawners.
    ///
    /// VScript: `CDOTAGameRules:SpawnAndReleaseCreeps` (`server`)
    pub fn spawn_and_release_creeps(self) { unsafe { raw::dota_m_CDOTAGameRules_SpawnAndReleaseCreeps(self.0) } }
    /// Spawn and release the next set of neutral camps.
    ///
    /// VScript: `CDOTAGameRules:SpawnNeutralCreeps` (`server`)
    pub fn spawn_neutral_creeps(self) { unsafe { raw::dota_m_CDOTAGameRules_SpawnNeutralCreeps(self.0) } }
    /// Get the current Gamerules state.
    ///
    /// VScript: `CDOTAGameRules:State_Get` (`both`)
    pub fn state_get(self) -> i32 { unsafe { raw::dota_m_CDOTAGameRules_State_Get(self.0) } }
    /// Attempt to spawn the appropriate couriers for this mode.
    ///
    /// VScript: `CDOTAPlayerController:CheckForCourierSpawning` (`server`)
    pub fn check_for_courier_spawning(self, hHero: Entity) -> Entity { Entity(unsafe { raw::dota_m_CDOTAPlayerController_CheckForCourierSpawning(self.0, hHero.0) }) }
    /// Get the player's hero.
    ///
    /// VScript: `CDOTAPlayerController:GetAssignedHero` (`server`)
    pub fn get_assigned_hero(self) -> Entity { Entity(unsafe { raw::dota_m_CDOTAPlayerController_GetAssignedHero(self.0) }) }
    /// Randoms this player's hero.
    ///
    /// VScript: `CDOTAPlayerController:MakeRandomHeroSelection` (`server`)
    pub fn make_random_hero_selection(self) { unsafe { raw::dota_m_CDOTAPlayerController_MakeRandomHeroSelection(self.0) } }
    /// Sets this player's hero .
    ///
    /// VScript: `CDOTAPlayerController:SetAssignedHeroEntity` (`server`)
    pub fn set_assigned_hero_entity(self, hHero: Entity) { unsafe { raw::dota_m_CDOTAPlayerController_SetAssignedHeroEntity(self.0, hHero.0) } }
    /// Set the kill cam unit for this hero.
    ///
    /// VScript: `CDOTAPlayerController:SetKillCamUnit` (`server`)
    pub fn set_kill_cam_unit(self, hEntity: Entity) { unsafe { raw::dota_m_CDOTAPlayerController_SetKillCamUnit(self.0, hEntity.0) } }
    /// Set the music status for this player, note this will only really apply if dota_music_battle_enable is off.
    ///
    /// VScript: `CDOTAPlayerController:SetMusicStatus` (`server`)
    pub fn set_music_status(self, nMusicStatus: i32, flIntensity: f32) { unsafe { raw::dota_m_CDOTAPlayerController_SetMusicStatus(self.0, nMusicStatus, flIntensity) } }
    /// Sets this player's hero selection.
    ///
    /// VScript: `CDOTAPlayerController:SetSelectedHero` (`server`)
    pub fn set_selected_hero(self, pszHeroName: &str) { unsafe { raw::dota_m_CDOTAPlayerController_SetSelectedHero(self.0, pszHeroName.as_ptr(), pszHeroName.len()) } }
    /// Spawn a courier for this player at the given position.
    ///
    /// VScript: `CDOTAPlayerController:SpawnCourierAtPosition` (`server`)
    pub fn spawn_courier_at_position(self, vLocation: Vec3) -> Entity { Entity(unsafe { raw::dota_m_CDOTAPlayerController_SpawnCourierAtPosition(self.0, vLocation.x, vLocation.y, vLocation.z) }) }
    /// Add a computer controlled bot.
    ///
    /// VScript: `CDOTATutorial:AddBot` (`server`)
    pub fn add_bot(self, arg1: &str, arg2: &str, arg3: &str, arg4: bool) -> bool { unsafe { raw::dota_m_CDOTATutorial_AddBot(self.0, arg1.as_ptr(), arg1.len(), arg2.as_ptr(), arg2.len(), arg3.as_ptr(), arg3.len(), if arg4 { 1 } else { 0 }) != 0 } }
    /// Add a quest to the quest log.
    ///
    /// VScript: `CDOTATutorial:AddQuest` (`server`)
    pub fn add_quest(self, arg1: &str, arg2: i32, arg3: &str, arg4: &str) { unsafe { raw::dota_m_CDOTATutorial_AddQuest(self.0, arg1.as_ptr(), arg1.len(), arg2, arg3.as_ptr(), arg3.len(), arg4.as_ptr(), arg4.len()) } }
    /// Add an item to the shop whitelist.
    ///
    /// VScript: `CDOTATutorial:AddShopWhitelistItem` (`server`)
    pub fn add_shop_whitelist_item(self, arg1: &str) { unsafe { raw::dota_m_CDOTATutorial_AddShopWhitelistItem(self.0, arg1.as_ptr(), arg1.len()) } }
    /// Complete a quest,.
    ///
    /// VScript: `CDOTATutorial:CompleteQuest` (`server`)
    pub fn complete_quest(self, arg1: &str) { unsafe { raw::dota_m_CDOTATutorial_CompleteQuest(self.0, arg1.as_ptr(), arg1.len()) } }
    /// Alert the player when a creep becomes agro to their hero.
    ///
    /// VScript: `CDOTATutorial:EnableCreepAggroViz` (`server`)
    pub fn enable_creep_aggro_viz(self, arg1: bool) { unsafe { raw::dota_m_CDOTATutorial_EnableCreepAggroViz(self.0, if arg1 { 1 } else { 0 }) } }
    /// Enable the tip to alert players how to find their hero.
    ///
    /// VScript: `CDOTATutorial:EnablePlayerOffscreenTip` (`server`)
    pub fn enable_player_offscreen_tip(self, arg1: bool) { unsafe { raw::dota_m_CDOTATutorial_EnablePlayerOffscreenTip(self.0, if arg1 { 1 } else { 0 }) } }
    /// Alert the player when a tower becomes agro to their hero.
    ///
    /// VScript: `CDOTATutorial:EnableTowerAggroViz` (`server`)
    pub fn enable_tower_aggro_viz(self, arg1: bool) { unsafe { raw::dota_m_CDOTATutorial_EnableTowerAggroViz(self.0, if arg1 { 1 } else { 0 }) } }
    /// End the tutorial.
    ///
    /// VScript: `CDOTATutorial:FinishTutorial` (`server`)
    pub fn finish_tutorial(self) { unsafe { raw::dota_m_CDOTATutorial_FinishTutorial(self.0) } }
    /// Remove an item from the shop whitelist.
    ///
    /// VScript: `CDOTATutorial:RemoveShopWhitelistItem` (`server`)
    pub fn remove_shop_whitelist_item(self, arg1: &str) { unsafe { raw::dota_m_CDOTATutorial_RemoveShopWhitelistItem(self.0, arg1.as_ptr(), arg1.len()) } }
    /// Select a hero for the local player.
    ///
    /// VScript: `CDOTATutorial:SelectHero` (`server`)
    pub fn select_hero(self, arg1: &str) { unsafe { raw::dota_m_CDOTATutorial_SelectHero(self.0, arg1.as_ptr(), arg1.len()) } }
    /// Select the team for the local player.
    ///
    /// VScript: `CDOTATutorial:SelectPlayerTeam` (`server`)
    pub fn select_player_team(self, arg1: &str) { unsafe { raw::dota_m_CDOTATutorial_SelectPlayerTeam(self.0, arg1.as_ptr(), arg1.len()) } }
    /// Set the current item guide.
    ///
    /// VScript: `CDOTATutorial:SetItemGuide` (`server`)
    pub fn set_item_guide(self, arg1: &str) { unsafe { raw::dota_m_CDOTATutorial_SetItemGuide(self.0, arg1.as_ptr(), arg1.len()) } }
    /// Set gold amount for the tutorial player.
    ///
    /// VScript: `CDOTATutorial:SetOrModifyPlayerGold` (`server`)
    pub fn set_or_modify_player_gold(self, arg1: i32, arg2: bool) { unsafe { raw::dota_m_CDOTATutorial_SetOrModifyPlayerGold(self.0, arg1, if arg2 { 1 } else { 0 }) } }
    /// Set players quick buy item.
    ///
    /// VScript: `CDOTATutorial:SetQuickBuy` (`server`)
    pub fn set_quick_buy(self, arg1: &str) { unsafe { raw::dota_m_CDOTATutorial_SetQuickBuy(self.0, arg1.as_ptr(), arg1.len()) } }
    /// Set the shop open or closed.
    ///
    /// VScript: `CDOTATutorial:SetShopOpen` (`server`)
    pub fn set_shop_open(self, arg1: bool) { unsafe { raw::dota_m_CDOTATutorial_SetShopOpen(self.0, if arg1 { 1 } else { 0 }) } }
    /// Set a tutorial convar.
    ///
    /// VScript: `CDOTATutorial:SetTutorialConvar` (`server`)
    pub fn set_tutorial_convar(self, arg1: &str, arg2: &str) { unsafe { raw::dota_m_CDOTATutorial_SetTutorialConvar(self.0, arg1.as_ptr(), arg1.len(), arg2.as_ptr(), arg2.len()) } }
    /// Set the UI to use a reduced version to focus attention to specific elements.
    ///
    /// VScript: `CDOTATutorial:SetTutorialUI` (`server`)
    pub fn set_tutorial_ui(self, arg1: i32) { unsafe { raw::dota_m_CDOTATutorial_SetTutorialUI(self.0, arg1) } }
    /// Initialize Tutorial Mode.
    ///
    /// VScript: `CDOTATutorial:StartTutorialMode` (`server`)
    pub fn start_tutorial_mode(self) { unsafe { raw::dota_m_CDOTATutorial_StartTutorialMode(self.0) } }
    /// Upgrade a specific ability for the local hero.
    ///
    /// VScript: `CDOTATutorial:UpgradePlayerAbility` (`server`)
    pub fn upgrade_player_ability(self, arg1: &str) { unsafe { raw::dota_m_CDOTATutorial_UpgradePlayerAbility(self.0, arg1.as_ptr(), arg1.len()) } }
    /// Starts a vote, based upon a table of parameters.
    ///
    /// VScript: `CDOTAVoteSystem:StartVote` (`server`)
    pub fn start_vote(self, arg1: Entity) { unsafe { raw::dota_m_CDOTAVoteSystem_StartVote(self.0, arg1.0) } }
    /// Override playbackrate.
    ///
    /// VScript: `CDOTA_Ability_Animation_Attack:SetPlaybackRate` (`server`)
    pub fn set_playback_rate(self, flRate: f32) { unsafe { raw::dota_m_CDOTA_Ability_Animation_Attack_SetPlaybackRate(self.0, flRate) } }
    /// Launch Spear to a target position from a source position.
    ///
    /// VScript: `CDOTA_Ability_DarkCarnival_Aghanim_Spear:LaunchSpear` (`server`)
    pub fn launch_spear(self, vTarget: Vec3, vStart: Vec3) { unsafe { raw::dota_m_CDOTA_Ability_DarkCarnival_Aghanim_Spear_LaunchSpear(self.0, vTarget.x, vTarget.y, vTarget.z, vStart.x, vStart.y, vStart.z) } }
    /// Applies a data driven modifier to the target.
    ///
    /// VScript: `CDOTA_Ability_DataDriven:ApplyDataDrivenModifier` (`server`)
    pub fn apply_data_driven_modifier(self, hCaster: Entity, hTarget: Entity, pszModifierName: &str, hModifierTable: Entity) -> Entity { Entity(unsafe { raw::dota_m_CDOTA_Ability_DataDriven_ApplyDataDrivenModifier(self.0, hCaster.0, hTarget.0, pszModifierName.as_ptr(), pszModifierName.len(), hModifierTable.0) }) }
    /// Applies a data driven thinker at the location.
    ///
    /// VScript: `CDOTA_Ability_DataDriven:ApplyDataDrivenThinker` (`server`)
    pub fn apply_data_driven_thinker(self, hCaster: Entity, vLocation: Vec3, pszModifierName: &str, hModifierTable: Entity) -> Entity { Entity(unsafe { raw::dota_m_CDOTA_Ability_DataDriven_ApplyDataDrivenThinker(self.0, hCaster.0, vLocation.x, vLocation.y, vLocation.z, pszModifierName.as_ptr(), pszModifierName.len(), hModifierTable.0) }) }
    /// Determine whether an issued command with no target is valid.
    ///
    /// VScript: `CDOTA_Ability_Lua:CastFilterResult` (`both`)
    pub fn cast_filter_result(self) -> i32 { unsafe { raw::dota_m_CDOTA_Ability_Lua_CastFilterResult(self.0) } }
    /// Determine whether an issued command on a location is valid.
    ///
    /// VScript: `CDOTA_Ability_Lua:CastFilterResultLocation` (`both`)
    pub fn cast_filter_result_location(self, vLocation: Vec3) -> i32 { unsafe { raw::dota_m_CDOTA_Ability_Lua_CastFilterResultLocation(self.0, vLocation.x, vLocation.y, vLocation.z) } }
    /// Determine whether an issued command on a target is valid.
    ///
    /// VScript: `CDOTA_Ability_Lua:CastFilterResultTarget` (`both`)
    pub fn cast_filter_result_target(self, hTarget: Entity) -> i32 { unsafe { raw::dota_m_CDOTA_Ability_Lua_CastFilterResultTarget(self.0, hTarget.0) } }
    /// Return casting animation of this ability.
    ///
    /// VScript: `CDOTA_Ability_Lua:GetCastAnimation` (`server`)
    pub fn get_cast_animation(self) -> i32 { unsafe { raw::dota_m_CDOTA_Ability_Lua_GetCastAnimation(self.0) } }
    /// Return channel animation of this ability.
    ///
    /// VScript: `CDOTA_Ability_Lua:GetChannelAnimation` (`server`)
    pub fn get_channel_animation(self) -> i32 { unsafe { raw::dota_m_CDOTA_Ability_Lua_GetChannelAnimation(self.0) } }
    /// Returns true if this ability can be used when not on the action panel.
    ///
    /// VScript: `CDOTA_Ability_Lua:IsHiddenAbilityCastable` (`both`)
    pub fn is_hidden_ability_castable(self) -> bool { unsafe { raw::dota_m_CDOTA_Ability_Lua_IsHiddenAbilityCastable(self.0) != 0 } }
    /// VScript: `CDOTA_Ability_Lua:OnAbilityUpgrade` (`server`)
    pub fn on_ability_upgrade(self, hUpgradeAbility: Entity) { unsafe { raw::dota_m_CDOTA_Ability_Lua_OnAbilityUpgrade(self.0, hUpgradeAbility.0) } }
    /// A hero has died in the vicinity (ie Urn), takes table of params.
    ///
    /// VScript: `CDOTA_Ability_Lua:OnHeroDiedNearby` (`server`)
    pub fn on_hero_died_nearby(self, unit: Entity, attacker: Entity, table: Entity) { unsafe { raw::dota_m_CDOTA_Ability_Lua_OnHeroDiedNearby(self.0, unit.0, attacker.0, table.0) } }
    /// Caster inventory changed.
    ///
    /// VScript: `CDOTA_Ability_Lua:OnInventoryContentsChanged` (`server`)
    pub fn on_inventory_contents_changed(self) { unsafe { raw::dota_m_CDOTA_Ability_Lua_OnInventoryContentsChanged(self.0) } }
    /// Caster equipped item.
    ///
    /// VScript: `CDOTA_Ability_Lua:OnItemEquipped` (`server`)
    pub fn on_item_equipped(self, hItem: Entity) { unsafe { raw::dota_m_CDOTA_Ability_Lua_OnItemEquipped(self.0, hItem.0) } }
    /// VScript: `CDOTA_Ability_Lua:OnOtherAbilityUpgraded`
    pub fn on_other_ability_upgraded(self) { unsafe { raw::dota_m_CDOTA_Ability_Lua_OnOtherAbilityUpgraded(self.0) } }
    /// Projectile has collided with a given target or reached its destination. If 'true` is returned, projectile would be destroyed.
    ///
    /// VScript: `CDOTA_Ability_Lua:OnProjectileHit` (`server`)
    pub fn on_projectile_hit(self, hTarget: Entity, vLocation: Vec3) -> bool { unsafe { raw::dota_m_CDOTA_Ability_Lua_OnProjectileHit(self.0, hTarget.0, vLocation.x, vLocation.y, vLocation.z) != 0 } }
    /// Projectile has collided with a given target or reached its destination. If 'true` is returned, projectile would be destroyed.
    ///
    /// VScript: `CDOTA_Ability_Lua:OnProjectileHitHandle` (`server`)
    pub fn on_projectile_hit_handle(self, hTarget: Entity, vLocation: Vec3, iProjectileHandle: i32) -> bool { unsafe { raw::dota_m_CDOTA_Ability_Lua_OnProjectileHitHandle(self.0, hTarget.0, vLocation.x, vLocation.y, vLocation.z, iProjectileHandle) != 0 } }
    /// Projectile has collided with a given target or reached its destination. If 'true` is returned, projectile would be destroyed.
    ///
    /// VScript: `CDOTA_Ability_Lua:OnProjectileHit_ExtraData` (`server`)
    pub fn on_projectile_hit_extra_data(self, hTarget: Entity, vLocation: Vec3, table: Entity) -> bool { unsafe { raw::dota_m_CDOTA_Ability_Lua_OnProjectileHit_ExtraData(self.0, hTarget.0, vLocation.x, vLocation.y, vLocation.z, table.0) != 0 } }
    /// Projectile is actively moving.
    ///
    /// VScript: `CDOTA_Ability_Lua:OnProjectileThink` (`server`)
    pub fn on_projectile_think(self, vLocation: Vec3) { unsafe { raw::dota_m_CDOTA_Ability_Lua_OnProjectileThink(self.0, vLocation.x, vLocation.y, vLocation.z) } }
    /// Projectile is actively moving.
    ///
    /// VScript: `CDOTA_Ability_Lua:OnProjectileThinkHandle` (`server`)
    pub fn on_projectile_think_handle(self, iProjectileHandle: i32) { unsafe { raw::dota_m_CDOTA_Ability_Lua_OnProjectileThinkHandle(self.0, iProjectileHandle) } }
    /// Projectile is actively moving.
    ///
    /// VScript: `CDOTA_Ability_Lua:OnProjectileThink_ExtraData` (`server`)
    pub fn on_projectile_think_extra_data(self, vLocation: Vec3, table: Entity) { unsafe { raw::dota_m_CDOTA_Ability_Lua_OnProjectileThink_ExtraData(self.0, vLocation.x, vLocation.y, vLocation.z, table.0) } }
    /// Special behavior when stolen by Spell Steal.
    ///
    /// VScript: `CDOTA_Ability_Lua:OnStolen` (`server`)
    pub fn on_stolen(self, hSourceAbility: Entity) { unsafe { raw::dota_m_CDOTA_Ability_Lua_OnStolen(self.0, hSourceAbility.0) } }
    /// Special behavior when lost by Spell Steal.
    ///
    /// VScript: `CDOTA_Ability_Lua:OnUnStolen` (`server`)
    pub fn on_un_stolen(self) { unsafe { raw::dota_m_CDOTA_Ability_Lua_OnUnStolen(self.0) } }
    /// VScript: `CDOTA_Ability_Lua:OtherAbilitiesAlwaysInterruptChanneling` (`server`)
    pub fn other_abilities_always_interrupt_channeling(self) -> bool { unsafe { raw::dota_m_CDOTA_Ability_Lua_OtherAbilitiesAlwaysInterruptChanneling(self.0) != 0 } }
    /// Return if an ability and its modifiers should pierce debuff immunity.
    ///
    /// VScript: `CDOTA_Ability_Lua:PiercesDebuffImmunity` (`both`)
    pub fn pierces_debuff_immunity(self) -> bool { unsafe { raw::dota_m_CDOTA_Ability_Lua_PiercesDebuffImmunity(self.0) != 0 } }
    /// Return the type of speech used.
    ///
    /// VScript: `CDOTA_Ability_Lua:SpeakTrigger` (`server`)
    pub fn speak_trigger(self) -> i32 { unsafe { raw::dota_m_CDOTA_Ability_Lua_SpeakTrigger(self.0) } }
    /// Number of times Nian has used the roar.
    ///
    /// VScript: `CDOTA_Ability_Nian_Roar:GetCastCount` (`server`)
    pub fn get_cast_count(self) -> i32 { unsafe { raw::dota_m_CDOTA_Ability_Nian_Roar_GetCastCount(self.0) } }
    /// VScript: `CDOTA_Buff:AddParticle` (`both`)
    pub fn add_particle(self, i: i32, bDestroyImmediately: bool, bStatusEffect: bool, iPriority: i32, bHeroEffect: bool, bOverheadEffect: bool) { unsafe { raw::dota_m_CDOTA_Buff_AddParticle(self.0, i, if bDestroyImmediately { 1 } else { 0 }, if bStatusEffect { 1 } else { 0 }, iPriority, if bHeroEffect { 1 } else { 0 }, if bOverheadEffect { 1 } else { 0 }) } }
    /// VScript: `CDOTA_Buff:CheckStateToTable` (`both`)
    pub fn check_state_to_table(self, table: Entity) { unsafe { raw::dota_m_CDOTA_Buff_CheckStateToTable(self.0, table.0) } }
    /// Decrease this modifier's stack count by 1.
    ///
    /// VScript: `CDOTA_Buff:DecrementStackCount` (`both`)
    pub fn decrement_stack_count(self) { unsafe { raw::dota_m_CDOTA_Buff_DecrementStackCount(self.0) } }
    /// Run all associated destroy functions, then remove the modifier.
    ///
    /// VScript: `CDOTA_Buff:Destroy` (`both`)
    pub fn destroy(self) { unsafe { raw::dota_m_CDOTA_Buff_Destroy(self.0) } }
    /// VScript: `CDOTA_Buff:DestroyOnExpire` (`both`)
    pub fn destroy_on_expire(self) -> bool { unsafe { raw::dota_m_CDOTA_Buff_DestroyOnExpire(self.0) != 0 } }
    /// Run all associated refresh functions on this modifier as if it was re-applied.
    ///
    /// VScript: `CDOTA_Buff:ForceRefresh` (`both`)
    pub fn force_refresh(self) { unsafe { raw::dota_m_CDOTA_Buff_ForceRefresh(self.0) } }
    /// Get the ability that generated the modifier.
    ///
    /// VScript: `CDOTA_Buff:GetAbility` (`both`)
    pub fn get_ability(self) -> Entity { Entity(unsafe { raw::dota_m_CDOTA_Buff_GetAbility(self.0) }) }
    /// Returns aura stickiness (default 0.5).
    ///
    /// VScript: `CDOTA_Buff:GetAuraDuration` (`both`)
    pub fn get_aura_duration(self) -> f32 { unsafe { raw::dota_m_CDOTA_Buff_GetAuraDuration(self.0) } }
    /// Returns the owner of the aura modifier, that applied this modifier. Always `nil` on the client.
    ///
    /// VScript: `CDOTA_Buff:GetAuraOwner` (`both`)
    pub fn get_aura_owner(self) -> Entity { Entity(unsafe { raw::dota_m_CDOTA_Buff_GetAuraOwner(self.0) }) }
    /// VScript: `CDOTA_Buff:GetDieTime` (`both`)
    pub fn get_die_time(self) -> f32 { unsafe { raw::dota_m_CDOTA_Buff_GetDieTime(self.0) } }
    /// VScript: `CDOTA_Buff:GetElapsedTime` (`both`)
    pub fn get_elapsed_time(self) -> f32 { unsafe { raw::dota_m_CDOTA_Buff_GetElapsedTime(self.0) } }
    /// VScript: `CDOTA_Buff:GetLastAppliedTime` (`both`)
    pub fn get_last_applied_time(self) -> f32 { unsafe { raw::dota_m_CDOTA_Buff_GetLastAppliedTime(self.0) } }
    /// Get the unit the modifier is parented to.
    ///
    /// VScript: `CDOTA_Buff:GetParent` (`both`)
    pub fn get_parent(self) -> Entity { Entity(unsafe { raw::dota_m_CDOTA_Buff_GetParent(self.0) }) }
    /// VScript: `CDOTA_Buff:GetRemainingTime` (`both`)
    pub fn get_remaining_time(self) -> f32 { unsafe { raw::dota_m_CDOTA_Buff_GetRemainingTime(self.0) } }
    /// VScript: `CDOTA_Buff:GetSerialNumber` (`both`)
    pub fn get_serial_number(self) -> i32 { unsafe { raw::dota_m_CDOTA_Buff_GetSerialNumber(self.0) } }
    /// VScript: `CDOTA_Buff:GetStackCount` (`both`)
    pub fn get_stack_count(self) -> i32 { unsafe { raw::dota_m_CDOTA_Buff_GetStackCount(self.0) } }
    /// VScript: `CDOTA_Buff:HasFunction` (`both`)
    pub fn has_function(self, iFunction: i32) -> bool { unsafe { raw::dota_m_CDOTA_Buff_HasFunction(self.0, iFunction) != 0 } }
    /// Increase this modifier's stack count by 1.
    ///
    /// VScript: `CDOTA_Buff:IncrementStackCount` (`both`)
    pub fn increment_stack_count(self) { unsafe { raw::dota_m_CDOTA_Buff_IncrementStackCount(self.0) } }
    /// VScript: `CDOTA_Buff:IsDebuff` (`both`)
    pub fn is_debuff(self) -> bool { unsafe { raw::dota_m_CDOTA_Buff_IsDebuff(self.0) != 0 } }
    /// VScript: `CDOTA_Buff:IsHexDebuff` (`both`)
    pub fn is_hex_debuff(self) -> bool { unsafe { raw::dota_m_CDOTA_Buff_IsHexDebuff(self.0) != 0 } }
    /// VScript: `CDOTA_Buff:IsStunDebuff` (`both`)
    pub fn is_stun_debuff(self) -> bool { unsafe { raw::dota_m_CDOTA_Buff_IsStunDebuff(self.0) != 0 } }
    /// VScript: `CDOTA_Buff:SendBuffRefreshToClients` (`server`)
    pub fn send_buff_refresh_to_clients(self) { unsafe { raw::dota_m_CDOTA_Buff_SendBuffRefreshToClients(self.0) } }
    /// VScript: `CDOTA_Buff:SetDuration` (`both`)
    pub fn set_duration(self, flDuration: f32, bInformClient: bool) { unsafe { raw::dota_m_CDOTA_Buff_SetDuration(self.0, flDuration, if bInformClient { 1 } else { 0 }) } }
    /// VScript: `CDOTA_Buff:SetOverheadEffectOffset` (`both`)
    pub fn set_overhead_effect_offset(self, flOffset: f32) -> bool { unsafe { raw::dota_m_CDOTA_Buff_SetOverheadEffectOffset(self.0, flOffset) != 0 } }
    /// VScript: `CDOTA_Buff:SetStackCount` (`both`)
    pub fn set_stack_count(self, iCount: i32) { unsafe { raw::dota_m_CDOTA_Buff_SetStackCount(self.0, iCount) } }
    /// Start this modifier's think function (OnIntervalThink) with the given interval (float).  To stop, call with -1.
    ///
    /// VScript: `CDOTA_Buff:StartIntervalThink` (`both`)
    pub fn start_interval_think(self, flInterval: f32) { unsafe { raw::dota_m_CDOTA_Buff_StartIntervalThink(self.0, flInterval) } }
    /// Create a new custom UI HUD element for the specified player(s).
    ///
    /// VScript: `CDOTA_CustomUIManager:DynamicHud_Create` (`server`)
    pub fn dynamic_hud_create(self, PlayerID_t_PlayerID____1_means_everyone__: i32, string_ElementID____should_be_unique___: &str, string_LayoutFileName: &str, table_DialogVariables____can_be_nil___: Entity) { unsafe { raw::dota_m_CDOTA_CustomUIManager_DynamicHud_Create(self.0, PlayerID_t_PlayerID____1_means_everyone__, string_ElementID____should_be_unique___.as_ptr(), string_ElementID____should_be_unique___.len(), string_LayoutFileName.as_ptr(), string_LayoutFileName.len(), table_DialogVariables____can_be_nil___.0) } }
    /// Destroy a custom hud element.
    ///
    /// VScript: `CDOTA_CustomUIManager:DynamicHud_Destroy` (`server`)
    pub fn dynamic_hud_destroy(self, PlayerID_t_PlayerID____1_means_everyone__: i32, string_ElementID: &str) { unsafe { raw::dota_m_CDOTA_CustomUIManager_DynamicHud_Destroy(self.0, PlayerID_t_PlayerID____1_means_everyone__, string_ElementID.as_ptr(), string_ElementID.len()) } }
    /// Add or modify dialog variables for an existing custom hud element.
    ///
    /// VScript: `CDOTA_CustomUIManager:DynamicHud_SetDialogVariables` (`server`)
    pub fn dynamic_hud_set_dialog_variables(self, PlayerID_t_PlayerID____1_means_everyone__: i32, string_ElementID: &str, table_DialogVariables: Entity) { unsafe { raw::dota_m_CDOTA_CustomUIManager_DynamicHud_SetDialogVariables(self.0, PlayerID_t_PlayerID____1_means_everyone__, string_ElementID.as_ptr(), string_ElementID.len(), table_DialogVariables.0) } }
    /// Toggle the visibility of an existing custom hud element.
    ///
    /// VScript: `CDOTA_CustomUIManager:DynamicHud_SetVisible` (`server`)
    pub fn dynamic_hud_set_visible(self, PlayerID_t_PlayerID____1_means_everyone__: i32, string_ElementID: &str, bool_Visible: bool) { unsafe { raw::dota_m_CDOTA_CustomUIManager_DynamicHud_SetVisible(self.0, PlayerID_t_PlayerID____1_means_everyone__, string_ElementID.as_ptr(), string_ElementID.len(), if bool_Visible { 1 } else { 0 }) } }
    /// VScript: `CDOTA_Item:CanBeUsedOutOfInventory` (`server`)
    pub fn can_be_used_out_of_inventory(self) -> bool { unsafe { raw::dota_m_CDOTA_Item_CanBeUsedOutOfInventory(self.0) != 0 } }
    /// Get the container for this item.
    ///
    /// VScript: `CDOTA_Item:GetContainer` (`server`)
    pub fn get_container(self) -> Entity { Entity(unsafe { raw::dota_m_CDOTA_Item_GetContainer(self.0) }) }
    /// VScript: `CDOTA_Item:GetCost` (`server`)
    pub fn get_cost(self) -> i32 { unsafe { raw::dota_m_CDOTA_Item_GetCost(self.0) } }
    /// Get the number of charges this item currently has.
    ///
    /// VScript: `CDOTA_Item:GetCurrentCharges` (`both`)
    pub fn get_current_charges(self) -> i32 { unsafe { raw::dota_m_CDOTA_Item_GetCurrentCharges(self.0) } }
    /// Get the initial number of charges this item has.
    ///
    /// VScript: `CDOTA_Item:GetInitialCharges` (`both`)
    pub fn get_initial_charges(self) -> i32 { unsafe { raw::dota_m_CDOTA_Item_GetInitialCharges(self.0) } }
    /// VScript: `CDOTA_Item:GetItemSlot` (`both`)
    pub fn get_item_slot(self) -> i32 { unsafe { raw::dota_m_CDOTA_Item_GetItemSlot(self.0) } }
    /// Gets whether item is unequipped or ready.
    ///
    /// VScript: `CDOTA_Item:GetItemState` (`server`)
    pub fn get_item_state(self) -> i32 { unsafe { raw::dota_m_CDOTA_Item_GetItemState(self.0) } }
    /// Get the purchase time of this item.
    ///
    /// VScript: `CDOTA_Item:GetPurchaseTime` (`server`)
    pub fn get_purchase_time(self) -> f32 { unsafe { raw::dota_m_CDOTA_Item_GetPurchaseTime(self.0) } }
    /// Get the purchaser for this item.
    ///
    /// VScript: `CDOTA_Item:GetPurchaser` (`server`)
    pub fn get_purchaser(self) -> Entity { Entity(unsafe { raw::dota_m_CDOTA_Item_GetPurchaser(self.0) }) }
    /// Get the number of secondary charges this item currently has.
    ///
    /// VScript: `CDOTA_Item:GetSecondaryCharges` (`both`)
    pub fn get_secondary_charges(self) -> i32 { unsafe { raw::dota_m_CDOTA_Item_GetSecondaryCharges(self.0) } }
    /// VScript: `CDOTA_Item:GetShareability` (`both`)
    pub fn get_shareability(self) -> i32 { unsafe { raw::dota_m_CDOTA_Item_GetShareability(self.0) } }
    /// Get the number of valueless charges this item currently has.
    ///
    /// VScript: `CDOTA_Item:GetValuelessCharges` (`server`)
    pub fn get_valueless_charges(self) -> i32 { unsafe { raw::dota_m_CDOTA_Item_GetValuelessCharges(self.0) } }
    /// VScript: `CDOTA_Item:IsActiveNeutral` (`server`)
    pub fn is_active_neutral(self) -> bool { unsafe { raw::dota_m_CDOTA_Item_IsActiveNeutral(self.0) != 0 } }
    /// VScript: `CDOTA_Item:IsAlertableItem` (`both`)
    pub fn is_alertable_item(self) -> bool { unsafe { raw::dota_m_CDOTA_Item_IsAlertableItem(self.0) != 0 } }
    /// VScript: `CDOTA_Item:IsCastOnPickup` (`both`)
    pub fn is_cast_on_pickup(self) -> bool { unsafe { raw::dota_m_CDOTA_Item_IsCastOnPickup(self.0) != 0 } }
    /// VScript: `CDOTA_Item:IsCombinable` (`server`)
    pub fn is_combinable(self) -> bool { unsafe { raw::dota_m_CDOTA_Item_IsCombinable(self.0) != 0 } }
    /// VScript: `CDOTA_Item:IsCombineLocked` (`server`)
    pub fn is_combine_locked(self) -> bool { unsafe { raw::dota_m_CDOTA_Item_IsCombineLocked(self.0) != 0 } }
    /// VScript: `CDOTA_Item:IsDisassemblable` (`both`)
    pub fn is_disassemblable(self) -> bool { unsafe { raw::dota_m_CDOTA_Item_IsDisassemblable(self.0) != 0 } }
    /// VScript: `CDOTA_Item:IsDroppable` (`both`)
    pub fn is_droppable(self) -> bool { unsafe { raw::dota_m_CDOTA_Item_IsDroppable(self.0) != 0 } }
    /// VScript: `CDOTA_Item:IsInBackpack` (`both`)
    pub fn is_in_backpack(self) -> bool { unsafe { raw::dota_m_CDOTA_Item_IsInBackpack(self.0) != 0 } }
    /// VScript: `CDOTA_Item:IsInStash`
    pub fn is_in_stash(self) -> bool { unsafe { raw::dota_m_CDOTA_Item_IsInStash(self.0) != 0 } }
    /// VScript: `CDOTA_Item:IsKillable` (`both`)
    pub fn is_killable(self) -> bool { unsafe { raw::dota_m_CDOTA_Item_IsKillable(self.0) != 0 } }
    /// Is this a permanent item?
    ///
    /// VScript: `CDOTA_Item:IsPermanent` (`both`)
    pub fn is_permanent(self) -> bool { unsafe { raw::dota_m_CDOTA_Item_IsPermanent(self.0) != 0 } }
    /// VScript: `CDOTA_Item:IsPurchasable` (`both`)
    pub fn is_purchasable(self) -> bool { unsafe { raw::dota_m_CDOTA_Item_IsPurchasable(self.0) != 0 } }
    /// VScript: `CDOTA_Item:IsRecipe` (`both`)
    pub fn is_recipe(self) -> bool { unsafe { raw::dota_m_CDOTA_Item_IsRecipe(self.0) != 0 } }
    /// VScript: `CDOTA_Item:IsRecipeGenerated` (`both`)
    pub fn is_recipe_generated(self) -> bool { unsafe { raw::dota_m_CDOTA_Item_IsRecipeGenerated(self.0) != 0 } }
    /// VScript: `CDOTA_Item:IsSellable` (`both`)
    pub fn is_sellable(self) -> bool { unsafe { raw::dota_m_CDOTA_Item_IsSellable(self.0) != 0 } }
    /// VScript: `CDOTA_Item:IsStackable` (`both`)
    pub fn is_stackable(self) -> bool { unsafe { raw::dota_m_CDOTA_Item_IsStackable(self.0) != 0 } }
    /// VScript: `CDOTA_Item:LaunchLoot` (`server`)
    pub fn launch_loot(self, bAutoUse: bool, flHeight: f32, flDuration: f32, vEndPoint: Vec3, hTeleportOwner: Entity) { unsafe { raw::dota_m_CDOTA_Item_LaunchLoot(self.0, if bAutoUse { 1 } else { 0 }, flHeight, flDuration, vEndPoint.x, vEndPoint.y, vEndPoint.z, hTeleportOwner.0) } }
    /// VScript: `CDOTA_Item:LaunchLootInitialHeight` (`server`)
    pub fn launch_loot_initial_height(self, bAutoUse: bool, flInitialHeight: f32, flLaunchHeight: f32, flDuration: f32, vEndPoint: Vec3) { unsafe { raw::dota_m_CDOTA_Item_LaunchLootInitialHeight(self.0, if bAutoUse { 1 } else { 0 }, flInitialHeight, flLaunchHeight, flDuration, vEndPoint.x, vEndPoint.y, vEndPoint.z) } }
    /// VScript: `CDOTA_Item:LaunchLootRequiredHeight` (`server`)
    pub fn launch_loot_required_height(self, bAutoUse: bool, flRequiredHeight: f32, flHeight: f32, flDuration: f32, vEndPoint: Vec3) { unsafe { raw::dota_m_CDOTA_Item_LaunchLootRequiredHeight(self.0, if bAutoUse { 1 } else { 0 }, flRequiredHeight, flHeight, flDuration, vEndPoint.x, vEndPoint.y, vEndPoint.z) } }
    /// Modifies the number of valueless charges on this item.
    ///
    /// VScript: `CDOTA_Item:ModifyNumValuelessCharges` (`server`)
    pub fn modify_num_valueless_charges(self, iCharges: i32) { unsafe { raw::dota_m_CDOTA_Item_ModifyNumValuelessCharges(self.0, iCharges) } }
    /// VScript: `CDOTA_Item:OnEquip` (`server`)
    pub fn on_equip(self) { unsafe { raw::dota_m_CDOTA_Item_OnEquip(self.0) } }
    /// VScript: `CDOTA_Item:OnUnequip` (`server`)
    pub fn on_unequip(self) { unsafe { raw::dota_m_CDOTA_Item_OnUnequip(self.0) } }
    /// VScript: `CDOTA_Item:RequiresCharges` (`both`)
    pub fn requires_charges(self) -> bool { unsafe { raw::dota_m_CDOTA_Item_RequiresCharges(self.0) != 0 } }
    /// VScript: `CDOTA_Item:SetCanBeUsedOutOfInventory` (`server`)
    pub fn set_can_be_used_out_of_inventory(self, bValue: bool) { unsafe { raw::dota_m_CDOTA_Item_SetCanBeUsedOutOfInventory(self.0, if bValue { 1 } else { 0 }) } }
    /// VScript: `CDOTA_Item:SetCastOnPickup` (`server`)
    pub fn set_cast_on_pickup(self, bCastOnPickUp: bool) { unsafe { raw::dota_m_CDOTA_Item_SetCastOnPickup(self.0, if bCastOnPickUp { 1 } else { 0 }) } }
    /// VScript: `CDOTA_Item:SetCombineLocked` (`server`)
    pub fn set_combine_locked(self, bCombineLocked: bool) { unsafe { raw::dota_m_CDOTA_Item_SetCombineLocked(self.0, if bCombineLocked { 1 } else { 0 }) } }
    /// Set the number of charges on this item.
    ///
    /// VScript: `CDOTA_Item:SetCurrentCharges` (`server`)
    pub fn set_current_charges(self, iCharges: i32) { unsafe { raw::dota_m_CDOTA_Item_SetCurrentCharges(self.0, iCharges) } }
    /// VScript: `CDOTA_Item:SetDroppable` (`server`)
    pub fn set_droppable(self, bDroppable: bool) { unsafe { raw::dota_m_CDOTA_Item_SetDroppable(self.0, if bDroppable { 1 } else { 0 }) } }
    /// Sets whether item is unequipped or ready.
    ///
    /// VScript: `CDOTA_Item:SetItemState` (`server`)
    pub fn set_item_state(self, iState: i32) { unsafe { raw::dota_m_CDOTA_Item_SetItemState(self.0, iState) } }
    /// VScript: `CDOTA_Item:SetOnlyPlayerHeroPickup` (`server`)
    pub fn set_only_player_hero_pickup(self, bOnlyPlayerHero: bool) { unsafe { raw::dota_m_CDOTA_Item_SetOnlyPlayerHeroPickup(self.0, if bOnlyPlayerHero { 1 } else { 0 }) } }
    /// Set the purchase time of this item.
    ///
    /// VScript: `CDOTA_Item:SetPurchaseTime` (`server`)
    pub fn set_purchase_time(self, flTime: f32) { unsafe { raw::dota_m_CDOTA_Item_SetPurchaseTime(self.0, flTime) } }
    /// Set the purchaser of record for this item.
    ///
    /// VScript: `CDOTA_Item:SetPurchaser` (`server`)
    pub fn set_purchaser(self, hPurchaser: Entity) { unsafe { raw::dota_m_CDOTA_Item_SetPurchaser(self.0, hPurchaser.0) } }
    /// Set the number of secondary charges on this item.
    ///
    /// VScript: `CDOTA_Item:SetSecondaryCharges` (`server`)
    pub fn set_secondary_charges(self, iCharges: i32) { unsafe { raw::dota_m_CDOTA_Item_SetSecondaryCharges(self.0, iCharges) } }
    /// VScript: `CDOTA_Item:SetSellable` (`server`)
    pub fn set_sellable(self, bSellable: bool) { unsafe { raw::dota_m_CDOTA_Item_SetSellable(self.0, if bSellable { 1 } else { 0 }) } }
    /// VScript: `CDOTA_Item:SetShareability` (`server`)
    pub fn set_shareability(self, iShareability: i32) { unsafe { raw::dota_m_CDOTA_Item_SetShareability(self.0, iShareability) } }
    /// VScript: `CDOTA_Item:SetStacksWithOtherOwners` (`server`)
    pub fn set_stacks_with_other_owners(self, bStacksWithOtherOwners: bool) { unsafe { raw::dota_m_CDOTA_Item_SetStacksWithOtherOwners(self.0, if bStacksWithOtherOwners { 1 } else { 0 }) } }
    /// VScript: `CDOTA_Item:SpendCharge` (`server`)
    pub fn spend_charge(self, flDelayRemove: f32) { unsafe { raw::dota_m_CDOTA_Item_SpendCharge(self.0, flDelayRemove) } }
    /// VScript: `CDOTA_Item:StacksWithOtherOwners` (`server`)
    pub fn stacks_with_other_owners(self) -> bool { unsafe { raw::dota_m_CDOTA_Item_StacksWithOtherOwners(self.0) != 0 } }
    /// Think this item.
    ///
    /// VScript: `CDOTA_Item:Think` (`server`)
    pub fn think(self) { unsafe { raw::dota_m_CDOTA_Item_Think(self.0) } }
    /// Set the life time of this item.
    ///
    /// VScript: `CDOTA_Item_BagOfGold:SetLifeTime` (`server`)
    pub fn set_life_time(self, flTime: f32) { unsafe { raw::dota_m_CDOTA_Item_BagOfGold_SetLifeTime(self.0, flTime) } }
    /// Clear the stored rune.
    ///
    /// VScript: `CDOTA_Item_EmptyBottle:ClearStoredRune` (`server`)
    pub fn clear_stored_rune(self) { unsafe { raw::dota_m_CDOTA_Item_EmptyBottle_ClearStoredRune(self.0) } }
    /// Place a rune in the bottle.
    ///
    /// VScript: `CDOTA_Item_EmptyBottle:OnRune` (`server`)
    pub fn on_rune(self, iRuneType: i32) -> bool { unsafe { raw::dota_m_CDOTA_Item_EmptyBottle_OnRune(self.0, iRuneType) != 0 } }
    /// Set the stored rune.
    ///
    /// VScript: `CDOTA_Item_EmptyBottle:SetStoredRune` (`server`)
    pub fn set_stored_rune(self, iRuneType: i32) { unsafe { raw::dota_m_CDOTA_Item_EmptyBottle_SetStoredRune(self.0, iRuneType) } }
    /// Returns true if this item can be picked up by the target unit.
    ///
    /// VScript: `CDOTA_Item_Lua:CanUnitPickUp` (`server`)
    pub fn can_unit_pick_up(self, hUnit: Entity) -> bool { unsafe { raw::dota_m_CDOTA_Item_Lua_CanUnitPickUp(self.0, hUnit.0) != 0 } }
    /// Runs when item's charge count changes. bSpent is true when the charge count change is coming from SpendCharge.
    ///
    /// VScript: `CDOTA_Item_Lua:OnChargeCountChanged` (`server`)
    pub fn on_charge_count_changed(self, bSpent: bool) { unsafe { raw::dota_m_CDOTA_Item_Lua_OnChargeCountChanged(self.0, if bSpent { 1 } else { 0 }) } }
    /// Returned the contained item.
    ///
    /// VScript: `CDOTA_Item_Physical:GetContainedItem` (`server`)
    pub fn get_contained_item(self) -> Entity { Entity(unsafe { raw::dota_m_CDOTA_Item_Physical_GetContainedItem(self.0) }) }
    /// Is this drop flagged as a loot drop?
    ///
    /// VScript: `CDOTA_Item_Physical:IsLoot` (`server`)
    pub fn is_loot(self) -> bool { unsafe { raw::dota_m_CDOTA_Item_Physical_IsLoot(self.0) != 0 } }
    /// Set the contained item.
    ///
    /// VScript: `CDOTA_Item_Physical:SetContainedItem` (`server`)
    pub fn set_contained_item(self, hItem: Entity) { unsafe { raw::dota_m_CDOTA_Item_Physical_SetContainedItem(self.0, hItem.0) } }
    /// Set if this drop is flagged as a loot drop.
    ///
    /// VScript: `CDOTA_Item_Physical:SetIsLoot` (`server`)
    pub fn set_is_loot(self, bIsLoot: bool) { unsafe { raw::dota_m_CDOTA_Item_Physical_SetIsLoot(self.0, if bIsLoot { 1 } else { 0 }) } }
    /// Cuts down this tree.
    ///
    /// VScript: `CDOTA_MapTree:CutDown` (`server`)
    pub fn cut_down(self, nTeamNumberKnownTo: i32) { unsafe { raw::dota_m_CDOTA_MapTree_CutDown(self.0, nTeamNumberKnownTo) } }
    /// Cuts down this tree.
    ///
    /// VScript: `CDOTA_MapTree:CutDownRegrowAfter` (`server`)
    pub fn cut_down_regrow_after(self, flRegrowAfter: f32, nTeamNumberKnownTo: i32) { unsafe { raw::dota_m_CDOTA_MapTree_CutDownRegrowAfter(self.0, flRegrowAfter, nTeamNumberKnownTo) } }
    /// Grows back the tree if it was cut down.
    ///
    /// VScript: `CDOTA_MapTree:GrowBack` (`server`)
    pub fn grow_back(self) { unsafe { raw::dota_m_CDOTA_MapTree_GrowBack(self.0) } }
    /// Returns true if the tree is standing, false if it has been cut down.
    ///
    /// VScript: `CDOTA_MapTree:IsStanding` (`server`)
    pub fn is_standing(self) -> bool { unsafe { raw::dota_m_CDOTA_MapTree_IsStanding(self.0) != 0 } }
    /// True/false if this modifier is active on illusions.
    ///
    /// VScript: `CDOTA_Modifier_Lua:AllowIllusionDuplicate` (`both`)
    pub fn allow_illusion_duplicate(self) -> bool { unsafe { raw::dota_m_CDOTA_Modifier_Lua_AllowIllusionDuplicate(self.0) != 0 } }
    /// VScript: `CDOTA_Modifier_Lua:CanParentBeAutoAttacked` (`both`)
    pub fn can_parent_be_auto_attacked(self) -> bool { unsafe { raw::dota_m_CDOTA_Modifier_Lua_CanParentBeAutoAttacked(self.0) != 0 } }
    /// Return the types of attributes applied to this modifier.
    ///
    /// VScript: `CDOTA_Modifier_Lua:GetAttributes` (`both`)
    pub fn get_attributes(self) -> i32 { unsafe { raw::dota_m_CDOTA_Modifier_Lua_GetAttributes(self.0) } }
    /// Return true/false if this entity should receive the aura under specific conditions.
    ///
    /// VScript: `CDOTA_Modifier_Lua:GetAuraEntityReject` (`both`)
    pub fn get_aura_entity_reject(self, hEntity: Entity) -> bool { unsafe { raw::dota_m_CDOTA_Modifier_Lua_GetAuraEntityReject(self.0, hEntity.0) != 0 } }
    /// Return the range around the parent this aura tries to apply its buff.
    ///
    /// VScript: `CDOTA_Modifier_Lua:GetAuraRadius` (`both`)
    pub fn get_aura_radius(self) -> f32 { unsafe { raw::dota_m_CDOTA_Modifier_Lua_GetAuraRadius(self.0) } }
    /// Return the unit flags this aura respects when placing buffs.
    ///
    /// VScript: `CDOTA_Modifier_Lua:GetAuraSearchFlags` (`both`)
    pub fn get_aura_search_flags(self) -> i32 { unsafe { raw::dota_m_CDOTA_Modifier_Lua_GetAuraSearchFlags(self.0) } }
    /// Return the teams this aura applies its buff to.
    ///
    /// VScript: `CDOTA_Modifier_Lua:GetAuraSearchTeam` (`both`)
    pub fn get_aura_search_team(self) -> i32 { unsafe { raw::dota_m_CDOTA_Modifier_Lua_GetAuraSearchTeam(self.0) } }
    /// Return the unit classifications this aura applies its buff to.
    ///
    /// VScript: `CDOTA_Modifier_Lua:GetAuraSearchType` (`both`)
    pub fn get_aura_search_type(self) -> i32 { unsafe { raw::dota_m_CDOTA_Modifier_Lua_GetAuraSearchType(self.0) } }
    /// A Modifier that listens to MODIFIER_PROPERTY_PREATTACK_CRITICALSTRIKE has to have a GetCritDamage implementation so we can know when to evaluate it. Value should be in 'times the original value format' e.g: 1.5 not 150.
    ///
    /// VScript: `CDOTA_Modifier_Lua:GetCritDamage` (`both`)
    pub fn get_crit_damage(self) -> f32 { unsafe { raw::dota_m_CDOTA_Modifier_Lua_GetCritDamage(self.0) } }
    /// Return the attach type of the particle system from GetEffectName.
    ///
    /// VScript: `CDOTA_Modifier_Lua:GetEffectAttachType` (`both`)
    pub fn get_effect_attach_type(self) -> i32 { unsafe { raw::dota_m_CDOTA_Modifier_Lua_GetEffectAttachType(self.0) } }
    /// Return the priority order this modifier will be applied over others.
    ///
    /// VScript: `CDOTA_Modifier_Lua:GetPriority` (`both`)
    pub fn get_priority(self) -> i32 { unsafe { raw::dota_m_CDOTA_Modifier_Lua_GetPriority(self.0) } }
    /// Relationship of this hero effect with those from other buffs (higher is more likely to be shown).
    ///
    /// VScript: `CDOTA_Modifier_Lua:HeroEffectPriority` (`both`)
    pub fn hero_effect_priority(self) -> i32 { unsafe { raw::dota_m_CDOTA_Modifier_Lua_HeroEffectPriority(self.0) } }
    /// True/false if this modifier is an aura.
    ///
    /// VScript: `CDOTA_Modifier_Lua:IsAura` (`both`)
    pub fn is_aura(self) -> bool { unsafe { raw::dota_m_CDOTA_Modifier_Lua_IsAura(self.0) != 0 } }
    /// True/false if this aura provides buffs when the parent is dead.
    ///
    /// VScript: `CDOTA_Modifier_Lua:IsAuraActiveOnDeath` (`both`)
    pub fn is_aura_active_on_death(self) -> bool { unsafe { raw::dota_m_CDOTA_Modifier_Lua_IsAuraActiveOnDeath(self.0) != 0 } }
    /// True/false if this modifier can be purged.
    ///
    /// VScript: `CDOTA_Modifier_Lua:IsPurgable` (`both`)
    pub fn is_purgable(self) -> bool { unsafe { raw::dota_m_CDOTA_Modifier_Lua_IsPurgable(self.0) != 0 } }
    /// True/false if this modifier can be purged by strong dispels.
    ///
    /// VScript: `CDOTA_Modifier_Lua:IsPurgeException` (`both`)
    pub fn is_purge_exception(self) -> bool { unsafe { raw::dota_m_CDOTA_Modifier_Lua_IsPurgeException(self.0) != 0 } }
    /// Runs when the modifier is created.
    ///
    /// VScript: `CDOTA_Modifier_Lua:OnCreated` (`both`)
    pub fn on_created(self, table: Entity) { unsafe { raw::dota_m_CDOTA_Modifier_Lua_OnCreated(self.0, table.0) } }
    /// Runs when the modifier is destroyed (after unit loses modifier).
    ///
    /// VScript: `CDOTA_Modifier_Lua:OnDestroy` (`both`)
    pub fn on_destroy(self) { unsafe { raw::dota_m_CDOTA_Modifier_Lua_OnDestroy(self.0) } }
    /// Runs when the think interval occurs.
    ///
    /// VScript: `CDOTA_Modifier_Lua:OnIntervalThink` (`both`)
    pub fn on_interval_think(self) { unsafe { raw::dota_m_CDOTA_Modifier_Lua_OnIntervalThink(self.0) } }
    /// Runs when the modifier is refreshed.
    ///
    /// VScript: `CDOTA_Modifier_Lua:OnRefresh` (`both`)
    pub fn on_refresh(self, table: Entity) { unsafe { raw::dota_m_CDOTA_Modifier_Lua_OnRefresh(self.0, table.0) } }
    /// Runs when the modifier is destroyed (before unit loses modifier).
    ///
    /// VScript: `CDOTA_Modifier_Lua:OnRemoved` (`both`)
    pub fn on_removed(self, bDeath: bool) { unsafe { raw::dota_m_CDOTA_Modifier_Lua_OnRemoved(self.0, if bDeath { 1 } else { 0 }) } }
    /// Runs when stack count changes (param is old count).
    ///
    /// VScript: `CDOTA_Modifier_Lua:OnStackCountChanged` (`both`)
    pub fn on_stack_count_changed(self, iStackCount: i32) { unsafe { raw::dota_m_CDOTA_Modifier_Lua_OnStackCountChanged(self.0, iStackCount) } }
    /// True/false if this modifier is removed when the parent dies.
    ///
    /// VScript: `CDOTA_Modifier_Lua:RemoveOnDeath` (`both`)
    pub fn remove_on_death(self) -> bool { unsafe { raw::dota_m_CDOTA_Modifier_Lua_RemoveOnDeath(self.0) != 0 } }
    /// VScript: `CDOTA_Modifier_Lua:SetHasCustomTransmitterData` (`both`)
    pub fn set_has_custom_transmitter_data(self, bHasCustomData: bool) { unsafe { raw::dota_m_CDOTA_Modifier_Lua_SetHasCustomTransmitterData(self.0, if bHasCustomData { 1 } else { 0 }) } }
    /// Apply the overhead offset to the attached effect.
    ///
    /// VScript: `CDOTA_Modifier_Lua:ShouldUseOverheadOffset` (`both`)
    pub fn should_use_overhead_offset(self) -> bool { unsafe { raw::dota_m_CDOTA_Modifier_Lua_ShouldUseOverheadOffset(self.0) != 0 } }
    /// Relationship of this status effect with those from other buffs (higher is more likely to be shown).
    ///
    /// VScript: `CDOTA_Modifier_Lua:StatusEffectPriority` (`both`)
    pub fn status_effect_priority(self) -> i32 { unsafe { raw::dota_m_CDOTA_Modifier_Lua_StatusEffectPriority(self.0) } }
    /// Starts the horizontal motion controller effects for this buff.  Returns true if successful.
    ///
    /// VScript: `CDOTA_Modifier_Lua_Horizontal_Motion:ApplyHorizontalMotionController` (`server`)
    pub fn apply_horizontal_motion_controller(self) -> bool { unsafe { raw::dota_m_CDOTA_Modifier_Lua_Horizontal_Motion_ApplyHorizontalMotionController(self.0) != 0 } }
    /// Called when the motion gets interrupted.
    ///
    /// VScript: `CDOTA_Modifier_Lua_Horizontal_Motion:OnHorizontalMotionInterrupted` (`server`)
    pub fn on_horizontal_motion_interrupted(self) { unsafe { raw::dota_m_CDOTA_Modifier_Lua_Horizontal_Motion_OnHorizontalMotionInterrupted(self.0) } }
    /// Set the priority.
    ///
    /// VScript: `CDOTA_Modifier_Lua_Horizontal_Motion:SetPriority` (`server`)
    pub fn set_priority(self, nMotionPriority: i32) { unsafe { raw::dota_m_CDOTA_Modifier_Lua_Horizontal_Motion_SetPriority(self.0, nMotionPriority) } }
    /// Perform any motion from the given interval on the NPC.
    ///
    /// VScript: `CDOTA_Modifier_Lua_Horizontal_Motion:UpdateHorizontalMotion` (`server`)
    pub fn update_horizontal_motion(self, me: Entity, dt: f32) { unsafe { raw::dota_m_CDOTA_Modifier_Lua_Horizontal_Motion_UpdateHorizontalMotion(self.0, me.0, dt) } }
    /// Starts the vertical motion controller effects for this buff.  Returns true if successful.
    ///
    /// VScript: `CDOTA_Modifier_Lua_Motion_Both:ApplyVerticalMotionController` (`server`)
    pub fn apply_vertical_motion_controller(self) -> bool { unsafe { raw::dota_m_CDOTA_Modifier_Lua_Motion_Both_ApplyVerticalMotionController(self.0) != 0 } }
    /// Called when the motion gets interrupted.
    ///
    /// VScript: `CDOTA_Modifier_Lua_Motion_Both:OnVerticalMotionInterrupted` (`server`)
    pub fn on_vertical_motion_interrupted(self) { unsafe { raw::dota_m_CDOTA_Modifier_Lua_Motion_Both_OnVerticalMotionInterrupted(self.0) } }
    /// Perform any motion from the given interval on the NPC.
    ///
    /// VScript: `CDOTA_Modifier_Lua_Motion_Both:UpdateVerticalMotion` (`server`)
    pub fn update_vertical_motion(self, me: Entity, dt: f32) { unsafe { raw::dota_m_CDOTA_Modifier_Lua_Motion_Both_UpdateVerticalMotion(self.0, me.0, dt) } }
    /// Get the priority.
    ///
    /// VScript: `CDOTA_Modifier_Lua_Vertical_Motion:GetMotionPriority` (`server`)
    pub fn get_motion_priority(self) -> i32 { unsafe { raw::dota_m_CDOTA_Modifier_Lua_Vertical_Motion_GetMotionPriority(self.0) } }
    /// Set the priority.
    ///
    /// VScript: `CDOTA_Modifier_Lua_Vertical_Motion:SetMotionPriority` (`server`)
    pub fn set_motion_priority(self, nMotionPriority: i32) { unsafe { raw::dota_m_CDOTA_Modifier_Lua_Vertical_Motion_SetMotionPriority(self.0, nMotionPriority) } }
    /// VScript: `CDOTA_NeutralSpawner:CreatePendingUnits` (`server`)
    pub fn create_pending_units(self) { unsafe { raw::dota_m_CDOTA_NeutralSpawner_CreatePendingUnits(self.0) } }
    /// VScript: `CDOTA_NeutralSpawner:SelectSpawnType` (`server`)
    pub fn select_spawn_type(self) { unsafe { raw::dota_m_CDOTA_NeutralSpawner_SelectSpawnType(self.0) } }
    /// VScript: `CDOTA_NeutralSpawner:SpawnNextBatch` (`server`)
    pub fn spawn_next_batch(self, bIgnoreBlockers: bool) { unsafe { raw::dota_m_CDOTA_NeutralSpawner_SpawnNextBatch(self.0, if bIgnoreBlockers { 1 } else { 0 }) } }
    /// VScript: `CDOTA_PlayerResource:AddAegisPickup` (`server`)
    pub fn add_aegis_pickup(self, iPlayerID: i32) { unsafe { raw::dota_m_CDOTA_PlayerResource_AddAegisPickup(self.0, iPlayerID) } }
    /// VScript: `CDOTA_PlayerResource:AddCandyEvent` (`server`)
    pub fn add_candy_event(self, iPlayerID: i32, nReason: i32) { unsafe { raw::dota_m_CDOTA_PlayerResource_AddCandyEvent(self.0, iPlayerID, nReason) } }
    /// VScript: `CDOTA_PlayerResource:AddClaimedFarm` (`server`)
    pub fn add_claimed_farm(self, iPlayerID: i32, flFarmValue: f32, bEarnedValue: bool) { unsafe { raw::dota_m_CDOTA_PlayerResource_AddClaimedFarm(self.0, iPlayerID, flFarmValue, if bEarnedValue { 1 } else { 0 }) } }
    /// VScript: `CDOTA_PlayerResource:AddGoldSpentOnSupport` (`server`)
    pub fn add_gold_spent_on_support(self, iPlayerID: i32, iCost: i32) { unsafe { raw::dota_m_CDOTA_PlayerResource_AddGoldSpentOnSupport(self.0, iPlayerID, iCost) } }
    /// VScript: `CDOTA_PlayerResource:AddNeutralItemToStash` (`server`)
    pub fn add_neutral_item_to_stash(self, iPlayerID: i32, nTeamNumber: i32, hItem: Entity) { unsafe { raw::dota_m_CDOTA_PlayerResource_AddNeutralItemToStash(self.0, iPlayerID, nTeamNumber, hItem.0) } }
    /// VScript: `CDOTA_PlayerResource:AddRunePickup` (`server`)
    pub fn add_rune_pickup(self, iPlayerID: i32, nRunes: i32) { unsafe { raw::dota_m_CDOTA_PlayerResource_AddRunePickup(self.0, iPlayerID, nRunes) } }
    /// VScript: `CDOTA_PlayerResource:AreUnitsSharedWithPlayerID` (`server`)
    pub fn are_units_shared_with_player_id(self, nUnitOwnerPlayerID: i32, nOtherPlayerID: i32) -> bool { unsafe { raw::dota_m_CDOTA_PlayerResource_AreUnitsSharedWithPlayerID(self.0, nUnitOwnerPlayerID, nOtherPlayerID) != 0 } }
    /// VScript: `CDOTA_PlayerResource:CanRepick` (`server`)
    pub fn can_repick(self, iPlayerID: i32) -> bool { unsafe { raw::dota_m_CDOTA_PlayerResource_CanRepick(self.0, iPlayerID) != 0 } }
    /// VScript: `CDOTA_PlayerResource:ClearKillsMatrix` (`server`)
    pub fn clear_kills_matrix(self, iPlayerID: i32) { unsafe { raw::dota_m_CDOTA_PlayerResource_ClearKillsMatrix(self.0, iPlayerID) } }
    /// VScript: `CDOTA_PlayerResource:ClearPlayer` (`server`)
    pub fn clear_player(self, iPlayerID: i32) { unsafe { raw::dota_m_CDOTA_PlayerResource_ClearPlayer(self.0, iPlayerID) } }
    /// VScript: `CDOTA_PlayerResource:ClearRawPlayerDamageMatrix` (`server`)
    pub fn clear_raw_player_damage_matrix(self, iPlayerID: i32) { unsafe { raw::dota_m_CDOTA_PlayerResource_ClearRawPlayerDamageMatrix(self.0, iPlayerID) } }
    /// VScript: `CDOTA_PlayerResource:GetAegisPickups` (`server`)
    pub fn get_aegis_pickups(self, iPlayerID: i32) -> i32 { unsafe { raw::dota_m_CDOTA_PlayerResource_GetAegisPickups(self.0, iPlayerID) } }
    /// VScript: `CDOTA_PlayerResource:GetBroadcasterChannel` (`server`)
    pub fn get_broadcaster_channel(self, iPlayerID: i32) -> i32 { unsafe { raw::dota_m_CDOTA_PlayerResource_GetBroadcasterChannel(self.0, iPlayerID) } }
    /// VScript: `CDOTA_PlayerResource:GetBroadcasterChannelSlot` (`server`)
    pub fn get_broadcaster_channel_slot(self, iPlayerID: i32) -> i32 { unsafe { raw::dota_m_CDOTA_PlayerResource_GetBroadcasterChannelSlot(self.0, iPlayerID) } }
    /// VScript: `CDOTA_PlayerResource:GetClaimedDenies` (`server`)
    pub fn get_claimed_denies(self, iPlayerID: i32) -> i32 { unsafe { raw::dota_m_CDOTA_PlayerResource_GetClaimedDenies(self.0, iPlayerID) } }
    /// VScript: `CDOTA_PlayerResource:GetClaimedFarm` (`server`)
    pub fn get_claimed_farm(self, iPlayerID: i32, bOnlyEarned: bool) -> f32 { unsafe { raw::dota_m_CDOTA_PlayerResource_GetClaimedFarm(self.0, iPlayerID, if bOnlyEarned { 1 } else { 0 }) } }
    /// VScript: `CDOTA_PlayerResource:GetClaimedMisses` (`server`)
    pub fn get_claimed_misses(self, iPlayerID: i32) -> i32 { unsafe { raw::dota_m_CDOTA_PlayerResource_GetClaimedMisses(self.0, iPlayerID) } }
    /// VScript: `CDOTA_PlayerResource:GetCreepDamageTaken` (`server`)
    pub fn get_creep_damage_taken(self, iPlayerID: i32, bTotal: bool) -> f32 { unsafe { raw::dota_m_CDOTA_PlayerResource_GetCreepDamageTaken(self.0, iPlayerID, if bTotal { 1 } else { 0 }) } }
    /// VScript: `CDOTA_PlayerResource:GetCustomBuybackCooldown` (`server`)
    pub fn get_custom_buyback_cooldown(self, iPlayerID: i32) -> f32 { unsafe { raw::dota_m_CDOTA_PlayerResource_GetCustomBuybackCooldown(self.0, iPlayerID) } }
    /// VScript: `CDOTA_PlayerResource:GetCustomBuybackCost` (`server`)
    pub fn get_custom_buyback_cost(self, iPlayerID: i32) -> i32 { unsafe { raw::dota_m_CDOTA_PlayerResource_GetCustomBuybackCost(self.0, iPlayerID) } }
    /// Get the current custom team assignment for this player.
    ///
    /// VScript: `CDOTA_PlayerResource:GetCustomTeamAssignment` (`server`)
    pub fn get_custom_team_assignment(self, iPlayerID: i32) -> i32 { unsafe { raw::dota_m_CDOTA_PlayerResource_GetCustomTeamAssignment(self.0, iPlayerID) } }
    /// VScript: `CDOTA_PlayerResource:GetDamageDoneToHero` (`server`)
    pub fn get_damage_done_to_hero(self, iPlayerID: i32, iVictimID: i32) -> f32 { unsafe { raw::dota_m_CDOTA_PlayerResource_GetDamageDoneToHero(self.0, iPlayerID, iVictimID) } }
    /// (nPlayerID).
    ///
    /// VScript: `CDOTA_PlayerResource:GetEventGameUpgrades` (`server`)
    pub fn get_event_game_upgrades(self, nPlayerID: i32) -> Entity { Entity(unsafe { raw::dota_m_CDOTA_PlayerResource_GetEventGameUpgrades(self.0, nPlayerID) }) }
    /// VScript: `CDOTA_PlayerResource:GetEventPointsForPlayerID` (`server`)
    pub fn get_event_points_for_player_id(self, nPlayerID: i32) -> i32 { unsafe { raw::dota_m_CDOTA_PlayerResource_GetEventPointsForPlayerID(self.0, nPlayerID) } }
    /// VScript: `CDOTA_PlayerResource:GetEventPremiumPoints` (`server`)
    pub fn get_event_premium_points(self, nPlayerID: i32) -> i32 { unsafe { raw::dota_m_CDOTA_PlayerResource_GetEventPremiumPoints(self.0, nPlayerID) } }
    /// VScript: `CDOTA_PlayerResource:GetGoldLostToDeath` (`server`)
    pub fn get_gold_lost_to_death(self, iPlayerID: i32) -> i32 { unsafe { raw::dota_m_CDOTA_PlayerResource_GetGoldLostToDeath(self.0, iPlayerID) } }
    /// VScript: `CDOTA_PlayerResource:GetGoldPerMin` (`server`)
    pub fn get_gold_per_min(self, iPlayerID: i32) -> f32 { unsafe { raw::dota_m_CDOTA_PlayerResource_GetGoldPerMin(self.0, iPlayerID) } }
    /// VScript: `CDOTA_PlayerResource:GetGoldSpentOnBuybacks` (`server`)
    pub fn get_gold_spent_on_buybacks(self, iPlayerID: i32) -> i32 { unsafe { raw::dota_m_CDOTA_PlayerResource_GetGoldSpentOnBuybacks(self.0, iPlayerID) } }
    /// VScript: `CDOTA_PlayerResource:GetGoldSpentOnConsumables` (`server`)
    pub fn get_gold_spent_on_consumables(self, iPlayerID: i32) -> i32 { unsafe { raw::dota_m_CDOTA_PlayerResource_GetGoldSpentOnConsumables(self.0, iPlayerID) } }
    /// VScript: `CDOTA_PlayerResource:GetGoldSpentOnItems` (`server`)
    pub fn get_gold_spent_on_items(self, iPlayerID: i32) -> i32 { unsafe { raw::dota_m_CDOTA_PlayerResource_GetGoldSpentOnItems(self.0, iPlayerID) } }
    /// VScript: `CDOTA_PlayerResource:GetGoldSpentOnSupport` (`server`)
    pub fn get_gold_spent_on_support(self, iPlayerID: i32) -> i32 { unsafe { raw::dota_m_CDOTA_PlayerResource_GetGoldSpentOnSupport(self.0, iPlayerID) } }
    /// VScript: `CDOTA_PlayerResource:GetHealing` (`server`)
    pub fn get_healing(self, iPlayerID: i32) -> f32 { unsafe { raw::dota_m_CDOTA_PlayerResource_GetHealing(self.0, iPlayerID) } }
    /// VScript: `CDOTA_PlayerResource:GetHeroDamageTaken` (`server`)
    pub fn get_hero_damage_taken(self, iPlayerID: i32, bTotal: bool) -> f32 { unsafe { raw::dota_m_CDOTA_PlayerResource_GetHeroDamageTaken(self.0, iPlayerID, if bTotal { 1 } else { 0 }) } }
    /// VScript: `CDOTA_PlayerResource:GetKillsDoneToHero` (`server`)
    pub fn get_kills_done_to_hero(self, iPlayerID: i32, iVictimID: i32) -> i32 { unsafe { raw::dota_m_CDOTA_PlayerResource_GetKillsDoneToHero(self.0, iPlayerID, iVictimID) } }
    /// (nPlayerID).
    ///
    /// VScript: `CDOTA_PlayerResource:GetLabyrinthEventGameHeroUnlocks` (`server`)
    pub fn get_labyrinth_event_game_hero_unlocks(self, nPlayerID: i32) -> Entity { Entity(unsafe { raw::dota_m_CDOTA_PlayerResource_GetLabyrinthEventGameHeroUnlocks(self.0, nPlayerID) }) }
    /// VScript: `CDOTA_PlayerResource:GetLastHitMultikill` (`server`)
    pub fn get_last_hit_multikill(self, iPlayerID: i32) -> i32 { unsafe { raw::dota_m_CDOTA_PlayerResource_GetLastHitMultikill(self.0, iPlayerID) } }
    /// VScript: `CDOTA_PlayerResource:GetLastHitStreak` (`server`)
    pub fn get_last_hit_streak(self, iPlayerID: i32) -> i32 { unsafe { raw::dota_m_CDOTA_PlayerResource_GetLastHitStreak(self.0, iPlayerID) } }
    /// VScript: `CDOTA_PlayerResource:GetMisses` (`server`)
    pub fn get_misses(self, iPlayerID: i32) -> i32 { unsafe { raw::dota_m_CDOTA_PlayerResource_GetMisses(self.0, iPlayerID) } }
    /// VScript: `CDOTA_PlayerResource:GetNearbyCreepDeaths` (`server`)
    pub fn get_nearby_creep_deaths(self, iPlayerID: i32) -> i32 { unsafe { raw::dota_m_CDOTA_PlayerResource_GetNearbyCreepDeaths(self.0, iPlayerID) } }
    /// VScript: `CDOTA_PlayerResource:GetNetWorth` (`server`)
    pub fn get_net_worth(self, iPlayerID: i32) -> i32 { unsafe { raw::dota_m_CDOTA_PlayerResource_GetNetWorth(self.0, iPlayerID) } }
    /// VScript: `CDOTA_PlayerResource:GetNetworkedEventActionClaimCount` (`server`)
    pub fn get_networked_event_action_claim_count(self, nPlayerID: i32, nEventID: i32, unActionID: i32) -> i32 { unsafe { raw::dota_m_CDOTA_PlayerResource_GetNetworkedEventActionClaimCount(self.0, nPlayerID, nEventID, unActionID) } }
    /// VScript: `CDOTA_PlayerResource:GetNetworkedEventActionClaimCountByName` (`server`)
    pub fn get_networked_event_action_claim_count_by_name(self, nPlayerID: i32, nEventID: i32, pActionName: &str) -> i32 { unsafe { raw::dota_m_CDOTA_PlayerResource_GetNetworkedEventActionClaimCountByName(self.0, nPlayerID, nEventID, pActionName.as_ptr(), pActionName.len()) } }
    /// VScript: `CDOTA_PlayerResource:GetNthCourierForTeam` (`server`)
    pub fn get_nth_courier_for_team(self, nCourierIndex: i32, nTeamNumber: i32) -> Entity { Entity(unsafe { raw::dota_m_CDOTA_PlayerResource_GetNthCourierForTeam(self.0, nCourierIndex, nTeamNumber) }) }
    /// VScript: `CDOTA_PlayerResource:GetNthPlayerIDOnTeam` (`server`)
    pub fn get_nth_player_id_on_team(self, iTeamNumber: i32, iNthPlayer: i32) -> i32 { unsafe { raw::dota_m_CDOTA_PlayerResource_GetNthPlayerIDOnTeam(self.0, iTeamNumber, iNthPlayer) } }
    /// Players on a valid team (radiant, dire, or custom*) who haven't abandoned the game.
    ///
    /// VScript: `CDOTA_PlayerResource:GetNumConnectedHumanPlayers` (`server`)
    pub fn get_num_connected_human_players(self) -> i32 { unsafe { raw::dota_m_CDOTA_PlayerResource_GetNumConnectedHumanPlayers(self.0) } }
    /// VScript: `CDOTA_PlayerResource:GetNumConsumablesPurchased` (`server`)
    pub fn get_num_consumables_purchased(self, iPlayerID: i32) -> i32 { unsafe { raw::dota_m_CDOTA_PlayerResource_GetNumConsumablesPurchased(self.0, iPlayerID) } }
    /// VScript: `CDOTA_PlayerResource:GetNumCouriersForTeam` (`server`)
    pub fn get_num_couriers_for_team(self, nTeamNumber: i32) -> i32 { unsafe { raw::dota_m_CDOTA_PlayerResource_GetNumCouriersForTeam(self.0, nTeamNumber) } }
    /// VScript: `CDOTA_PlayerResource:GetNumItemsPurchased` (`server`)
    pub fn get_num_items_purchased(self, iPlayerID: i32) -> i32 { unsafe { raw::dota_m_CDOTA_PlayerResource_GetNumItemsPurchased(self.0, iPlayerID) } }
    /// Returns player entity for a player with specified id. Player entity represents a single connection, so a different entity might be returned. When player is disconnected nil would be returned.
    ///
    /// VScript: `CDOTA_PlayerResource:GetPlayer` (`server`)
    pub fn get_player(self, iPlayerID: i32) -> Entity { Entity(unsafe { raw::dota_m_CDOTA_PlayerResource_GetPlayer(self.0, iPlayerID) }) }
    /// Includes spectators and players not assigned to a team.
    ///
    /// VScript: `CDOTA_PlayerResource:GetPlayerCount` (`server`)
    pub fn get_player_count(self) -> i32 { unsafe { raw::dota_m_CDOTA_PlayerResource_GetPlayerCount(self.0) } }
    /// VScript: `CDOTA_PlayerResource:GetPlayerCountForTeam` (`server`)
    pub fn get_player_count_for_team(self, iTeam: i32) -> i32 { unsafe { raw::dota_m_CDOTA_PlayerResource_GetPlayerCountForTeam(self.0, iTeam) } }
    /// VScript: `CDOTA_PlayerResource:GetPlayerLoadedCompletely` (`server`)
    pub fn get_player_loaded_completely(self, iPlayerID: i32) -> bool { unsafe { raw::dota_m_CDOTA_PlayerResource_GetPlayerLoadedCompletely(self.0, iPlayerID) != 0 } }
    /// VScript: `CDOTA_PlayerResource:GetPreferredCourierForPlayer` (`server`)
    pub fn get_preferred_courier_for_player(self, nPlayerId: i32) -> Entity { Entity(unsafe { raw::dota_m_CDOTA_PlayerResource_GetPreferredCourierForPlayer(self.0, nPlayerId) }) }
    /// VScript: `CDOTA_PlayerResource:GetRawPlayerDamage` (`server`)
    pub fn get_raw_player_damage(self, iPlayerID: i32) -> f32 { unsafe { raw::dota_m_CDOTA_PlayerResource_GetRawPlayerDamage(self.0, iPlayerID) } }
    /// VScript: `CDOTA_PlayerResource:GetReliableGold` (`server`)
    pub fn get_reliable_gold(self, iPlayerID: i32) -> i32 { unsafe { raw::dota_m_CDOTA_PlayerResource_GetReliableGold(self.0, iPlayerID) } }
    /// VScript: `CDOTA_PlayerResource:GetRespawnSeconds` (`server`)
    pub fn get_respawn_seconds(self, iPlayerID: i32) -> i32 { unsafe { raw::dota_m_CDOTA_PlayerResource_GetRespawnSeconds(self.0, iPlayerID) } }
    /// VScript: `CDOTA_PlayerResource:GetRoshanKills` (`server`)
    pub fn get_roshan_kills(self, iPlayerID: i32) -> i32 { unsafe { raw::dota_m_CDOTA_PlayerResource_GetRoshanKills(self.0, iPlayerID) } }
    /// VScript: `CDOTA_PlayerResource:GetRunePickups` (`server`)
    pub fn get_rune_pickups(self, iPlayerID: i32) -> i32 { unsafe { raw::dota_m_CDOTA_PlayerResource_GetRunePickups(self.0, iPlayerID) } }
    /// VScript: `CDOTA_PlayerResource:GetSelectedHeroEntity` (`server`)
    pub fn get_selected_hero_entity(self, iPlayerID: i32) -> Entity { Entity(unsafe { raw::dota_m_CDOTA_PlayerResource_GetSelectedHeroEntity(self.0, iPlayerID) }) }
    /// VScript: `CDOTA_PlayerResource:GetSelectedHeroID` (`server`)
    pub fn get_selected_hero_id(self, iPlayerID: i32) -> i32 { unsafe { raw::dota_m_CDOTA_PlayerResource_GetSelectedHeroID(self.0, iPlayerID) } }
    /// VScript: `CDOTA_PlayerResource:GetSteamAccountID` (`server`)
    pub fn get_steam_account_id(self, iPlayerID: i32) -> i32 { unsafe { raw::dota_m_CDOTA_PlayerResource_GetSteamAccountID(self.0, iPlayerID) } }
    /// VScript: `CDOTA_PlayerResource:GetStuns` (`server`)
    pub fn get_stuns(self, iPlayerID: i32) -> f32 { unsafe { raw::dota_m_CDOTA_PlayerResource_GetStuns(self.0, iPlayerID) } }
    /// VScript: `CDOTA_PlayerResource:GetTeamKills` (`server`)
    pub fn get_team_kills(self, iTeam: i32) -> i32 { unsafe { raw::dota_m_CDOTA_PlayerResource_GetTeamKills(self.0, iTeam) } }
    /// (Deprecated: use GetNumConnectedHumanPlayers) Players on a valid team (radiant, dire, or custom*) who haven't abandoned the game.
    ///
    /// VScript: `CDOTA_PlayerResource:GetTeamPlayerCount` (`server`)
    pub fn get_team_player_count(self) -> i32 { unsafe { raw::dota_m_CDOTA_PlayerResource_GetTeamPlayerCount(self.0) } }
    /// VScript: `CDOTA_PlayerResource:GetTimeOfLastConsumablePurchase` (`server`)
    pub fn get_time_of_last_consumable_purchase(self, iPlayerID: i32) -> f32 { unsafe { raw::dota_m_CDOTA_PlayerResource_GetTimeOfLastConsumablePurchase(self.0, iPlayerID) } }
    /// VScript: `CDOTA_PlayerResource:GetTimeOfLastDeath` (`server`)
    pub fn get_time_of_last_death(self, iPlayerID: i32) -> f32 { unsafe { raw::dota_m_CDOTA_PlayerResource_GetTimeOfLastDeath(self.0, iPlayerID) } }
    /// VScript: `CDOTA_PlayerResource:GetTimeOfLastItemPurchase` (`server`)
    pub fn get_time_of_last_item_purchase(self, iPlayerID: i32) -> f32 { unsafe { raw::dota_m_CDOTA_PlayerResource_GetTimeOfLastItemPurchase(self.0, iPlayerID) } }
    /// VScript: `CDOTA_PlayerResource:GetTotalEarnedGold` (`server`)
    pub fn get_total_earned_gold(self, iPlayerID: i32) -> i32 { unsafe { raw::dota_m_CDOTA_PlayerResource_GetTotalEarnedGold(self.0, iPlayerID) } }
    /// VScript: `CDOTA_PlayerResource:GetTotalEarnedXP` (`server`)
    pub fn get_total_earned_xp(self, iPlayerID: i32) -> i32 { unsafe { raw::dota_m_CDOTA_PlayerResource_GetTotalEarnedXP(self.0, iPlayerID) } }
    /// VScript: `CDOTA_PlayerResource:GetTotalGoldSpent` (`server`)
    pub fn get_total_gold_spent(self, iPlayerID: i32) -> i32 { unsafe { raw::dota_m_CDOTA_PlayerResource_GetTotalGoldSpent(self.0, iPlayerID) } }
    /// VScript: `CDOTA_PlayerResource:GetTowerDamageTaken` (`server`)
    pub fn get_tower_damage_taken(self, iPlayerID: i32, bTotal: bool) -> f32 { unsafe { raw::dota_m_CDOTA_PlayerResource_GetTowerDamageTaken(self.0, iPlayerID, if bTotal { 1 } else { 0 }) } }
    /// VScript: `CDOTA_PlayerResource:GetTowerKills` (`server`)
    pub fn get_tower_kills(self, iPlayerID: i32) -> i32 { unsafe { raw::dota_m_CDOTA_PlayerResource_GetTowerKills(self.0, iPlayerID) } }
    /// VScript: `CDOTA_PlayerResource:GetUnitShareMaskForPlayer` (`server`)
    pub fn get_unit_share_mask_for_player(self, nPlayerID: i32, nOtherPlayerID: i32) -> i32 { unsafe { raw::dota_m_CDOTA_PlayerResource_GetUnitShareMaskForPlayer(self.0, nPlayerID, nOtherPlayerID) } }
    /// VScript: `CDOTA_PlayerResource:GetUnreliableGold` (`server`)
    pub fn get_unreliable_gold(self, iPlayerID: i32) -> i32 { unsafe { raw::dota_m_CDOTA_PlayerResource_GetUnreliableGold(self.0, iPlayerID) } }
    /// VScript: `CDOTA_PlayerResource:GetXPPerMin` (`server`)
    pub fn get_xp_per_min(self, iPlayerID: i32) -> f32 { unsafe { raw::dota_m_CDOTA_PlayerResource_GetXPPerMin(self.0, iPlayerID) } }
    /// Does this player have a custom game ticket for this game?
    ///
    /// VScript: `CDOTA_PlayerResource:HasCustomGameTicketForPlayerID` (`server`)
    pub fn has_custom_game_ticket_for_player_id(self, iPlayerID: i32) -> bool { unsafe { raw::dota_m_CDOTA_PlayerResource_HasCustomGameTicketForPlayerID(self.0, iPlayerID) != 0 } }
    /// VScript: `CDOTA_PlayerResource:HasRandomed` (`server`)
    pub fn has_randomed(self, iPlayerID: i32) -> bool { unsafe { raw::dota_m_CDOTA_PlayerResource_HasRandomed(self.0, iPlayerID) != 0 } }
    /// VScript: `CDOTA_PlayerResource:HasSelectedHero` (`server`)
    pub fn has_selected_hero(self, iPlayerID: i32) -> bool { unsafe { raw::dota_m_CDOTA_PlayerResource_HasSelectedHero(self.0, iPlayerID) != 0 } }
    /// VScript: `CDOTA_PlayerResource:HasSetNetworkedEventActionClaimCount` (`server`)
    pub fn has_set_networked_event_action_claim_count(self) -> bool { unsafe { raw::dota_m_CDOTA_PlayerResource_HasSetNetworkedEventActionClaimCount(self.0) != 0 } }
    /// VScript: `CDOTA_PlayerResource:HaveAllPlayersJoined` (`server`)
    pub fn have_all_players_joined(self) -> bool { unsafe { raw::dota_m_CDOTA_PlayerResource_HaveAllPlayersJoined(self.0) != 0 } }
    /// VScript: `CDOTA_PlayerResource:IncrementClaimedDenies` (`server`)
    pub fn increment_claimed_denies(self, iPlayerID: i32, nValue: i32) { unsafe { raw::dota_m_CDOTA_PlayerResource_IncrementClaimedDenies(self.0, iPlayerID, nValue) } }
    /// VScript: `CDOTA_PlayerResource:IncrementClaimedMisses` (`server`)
    pub fn increment_claimed_misses(self, iPlayerID: i32, nValue: i32) { unsafe { raw::dota_m_CDOTA_PlayerResource_IncrementClaimedMisses(self.0, iPlayerID, nValue) } }
    /// VScript: `CDOTA_PlayerResource:IncrementMisses` (`server`)
    pub fn increment_misses(self, iPlayerID: i32, nValue: i32) { unsafe { raw::dota_m_CDOTA_PlayerResource_IncrementMisses(self.0, iPlayerID, nValue) } }
    /// VScript: `CDOTA_PlayerResource:IncrementTotalEarnedXP` (`server`)
    pub fn increment_total_earned_xp(self, iPlayerID: i32, iXP: i32, nReason: i32) { unsafe { raw::dota_m_CDOTA_PlayerResource_IncrementTotalEarnedXP(self.0, iPlayerID, iXP, nReason) } }
    /// VScript: `CDOTA_PlayerResource:IsBroadcaster` (`server`)
    pub fn is_broadcaster(self, iPlayerID: i32) -> bool { unsafe { raw::dota_m_CDOTA_PlayerResource_IsBroadcaster(self.0, iPlayerID) != 0 } }
    /// VScript: `CDOTA_PlayerResource:IsDisableHelpSetForPlayerID` (`server`)
    pub fn is_disable_help_set_for_player_id(self, nPlayerID: i32, nOtherPlayerID: i32) -> bool { unsafe { raw::dota_m_CDOTA_PlayerResource_IsDisableHelpSetForPlayerID(self.0, nPlayerID, nOtherPlayerID) != 0 } }
    /// VScript: `CDOTA_PlayerResource:IsFakeClient` (`server`)
    pub fn is_fake_client(self, iPlayerID: i32) -> bool { unsafe { raw::dota_m_CDOTA_PlayerResource_IsFakeClient(self.0, iPlayerID) != 0 } }
    /// VScript: `CDOTA_PlayerResource:IsHeroSelected` (`server`)
    pub fn is_hero_selected(self, pHeroname: &str, bIgnoreUnrevealedPick: bool) -> bool { unsafe { raw::dota_m_CDOTA_PlayerResource_IsHeroSelected(self.0, pHeroname.as_ptr(), pHeroname.len(), if bIgnoreUnrevealedPick { 1 } else { 0 }) != 0 } }
    /// VScript: `CDOTA_PlayerResource:IsHeroSharedWithPlayerID` (`server`)
    pub fn is_hero_shared_with_player_id(self, nUnitOwnerPlayerID: i32, nOtherPlayerID: i32) -> bool { unsafe { raw::dota_m_CDOTA_PlayerResource_IsHeroSharedWithPlayerID(self.0, nUnitOwnerPlayerID, nOtherPlayerID) != 0 } }
    /// VScript: `CDOTA_PlayerResource:IsValidPlayer` (`server`)
    pub fn is_valid_player(self, iPlayerID: i32) -> bool { unsafe { raw::dota_m_CDOTA_PlayerResource_IsValidPlayer(self.0, iPlayerID) != 0 } }
    /// VScript: `CDOTA_PlayerResource:IsValidPlayerID` (`server`)
    pub fn is_valid_player_id(self, iPlayerID: i32) -> bool { unsafe { raw::dota_m_CDOTA_PlayerResource_IsValidPlayerID(self.0, iPlayerID) != 0 } }
    /// VScript: `CDOTA_PlayerResource:IsValidTeamPlayer` (`server`)
    pub fn is_valid_team_player(self, iPlayerID: i32) -> bool { unsafe { raw::dota_m_CDOTA_PlayerResource_IsValidTeamPlayer(self.0, iPlayerID) != 0 } }
    /// VScript: `CDOTA_PlayerResource:IsValidTeamPlayerID` (`server`)
    pub fn is_valid_team_player_id(self, nPlayerID: i32) -> bool { unsafe { raw::dota_m_CDOTA_PlayerResource_IsValidTeamPlayerID(self.0, nPlayerID) != 0 } }
    /// VScript: `CDOTA_PlayerResource:NumPlayers` (`server`)
    pub fn num_players(self) -> i32 { unsafe { raw::dota_m_CDOTA_PlayerResource_NumPlayers(self.0) } }
    /// VScript: `CDOTA_PlayerResource:NumTeamPlayers` (`server`)
    pub fn num_team_players(self) -> i32 { unsafe { raw::dota_m_CDOTA_PlayerResource_NumTeamPlayers(self.0) } }
    /// Increment or decrement consumable charges (nPlayerID, item_definition_index, nChargeIncrementOrDecrement).
    ///
    /// VScript: `CDOTA_PlayerResource:RecordConsumableAbilityChargeChange` (`server`)
    pub fn record_consumable_ability_charge_change(self, iPlayerID: i32, item_definition_index: i32, nChargeIncrementOrDecrement: i32) { unsafe { raw::dota_m_CDOTA_PlayerResource_RecordConsumableAbilityChargeChange(self.0, iPlayerID, item_definition_index, nChargeIncrementOrDecrement) } }
    /// VScript: `CDOTA_PlayerResource:RecordEventActionGrant` (`server`)
    pub fn record_event_action_grant(self, iPlayerID: i32, eEvent: i32, unActionID: i32, unAudit: i32, unQuantity: i32, unAuditData: i32) { unsafe { raw::dota_m_CDOTA_PlayerResource_RecordEventActionGrant(self.0, iPlayerID, eEvent, unActionID, unAudit, unQuantity, unAuditData) } }
    /// VScript: `CDOTA_PlayerResource:RecordEventActionGrantForPrimaryEvent` (`server`)
    pub fn record_event_action_grant_for_primary_event(self, iPlayerID: i32, pszActionName: &str, unAudit: i32, unQuantity: i32, unAuditData: i32) { unsafe { raw::dota_m_CDOTA_PlayerResource_RecordEventActionGrantForPrimaryEvent(self.0, iPlayerID, pszActionName.as_ptr(), pszActionName.len(), unAudit, unQuantity, unAuditData) } }
    /// Replaces the player's hero with a new one of the specified class, gold and XP.
    ///
    /// VScript: `CDOTA_PlayerResource:ReplaceHeroWith` (`server`)
    pub fn replace_hero_with(self, iPlayerID: i32, pszHeroClass: &str, nGold: i32, nXP: i32) -> Entity { Entity(unsafe { raw::dota_m_CDOTA_PlayerResource_ReplaceHeroWith(self.0, iPlayerID, pszHeroClass.as_ptr(), pszHeroClass.len(), nGold, nXP) }) }
    /// Replaces the player's hero with a new one of the specified class, gold and XP, without transferring items/abilities if same hero.
    ///
    /// VScript: `CDOTA_PlayerResource:ReplaceHeroWithNoTransfer` (`server`)
    pub fn replace_hero_with_no_transfer(self, iPlayerID: i32, pszHeroClass: &str, nGold: i32, nXP: i32) -> Entity { Entity(unsafe { raw::dota_m_CDOTA_PlayerResource_ReplaceHeroWithNoTransfer(self.0, iPlayerID, pszHeroClass.as_ptr(), pszHeroClass.len(), nGold, nXP) }) }
    /// VScript: `CDOTA_PlayerResource:ResetBuybackCostTime` (`server`)
    pub fn reset_buyback_cost_time(self, nPlayerID: i32) { unsafe { raw::dota_m_CDOTA_PlayerResource_ResetBuybackCostTime(self.0, nPlayerID) } }
    /// VScript: `CDOTA_PlayerResource:ResetTotalEarnedGold` (`server`)
    pub fn reset_total_earned_gold(self, iPlayerID: i32) { unsafe { raw::dota_m_CDOTA_PlayerResource_ResetTotalEarnedGold(self.0, iPlayerID) } }
    /// Force the given player's camera to follow the given entity.
    ///
    /// VScript: `CDOTA_PlayerResource:SetCameraTarget` (`server`)
    pub fn set_camera_target(self, nPlayerID: i32, hTarget: Entity) { unsafe { raw::dota_m_CDOTA_PlayerResource_SetCameraTarget(self.0, nPlayerID, hTarget.0) } }
    /// VScript: `CDOTA_PlayerResource:SetCanRepick` (`server`)
    pub fn set_can_repick(self, iPlayerID: i32, bCanRepick: bool) { unsafe { raw::dota_m_CDOTA_PlayerResource_SetCanRepick(self.0, iPlayerID, if bCanRepick { 1 } else { 0 }) } }
    /// Set the buyback cooldown for this player.
    ///
    /// VScript: `CDOTA_PlayerResource:SetCustomBuybackCooldown` (`server`)
    pub fn set_custom_buyback_cooldown(self, iPlayerID: i32, flCooldownTime: f32) { unsafe { raw::dota_m_CDOTA_PlayerResource_SetCustomBuybackCooldown(self.0, iPlayerID, flCooldownTime) } }
    /// Set the buyback cost for this player.
    ///
    /// VScript: `CDOTA_PlayerResource:SetCustomBuybackCost` (`server`)
    pub fn set_custom_buyback_cost(self, iPlayerID: i32, iGoldCost: i32) { unsafe { raw::dota_m_CDOTA_PlayerResource_SetCustomBuybackCost(self.0, iPlayerID, iGoldCost) } }
    /// VScript: `CDOTA_PlayerResource:SetCustomIntParam` (`server`)
    pub fn set_custom_int_param(self, iPlayerID: i32, iParam: i32) { unsafe { raw::dota_m_CDOTA_PlayerResource_SetCustomIntParam(self.0, iPlayerID, iParam) } }
    /// Set custom color for player.
    ///
    /// VScript: `CDOTA_PlayerResource:SetCustomPlayerColor` (`server`)
    pub fn set_custom_player_color(self, iPlayerID: i32, r: i32, g: i32, b: i32) { unsafe { raw::dota_m_CDOTA_PlayerResource_SetCustomPlayerColor(self.0, iPlayerID, r, g, b) } }
    /// Set custom team assignment for this player.
    ///
    /// VScript: `CDOTA_PlayerResource:SetCustomTeamAssignment` (`server`)
    pub fn set_custom_team_assignment(self, iPlayerID: i32, iTeamAssignment: i32) { unsafe { raw::dota_m_CDOTA_PlayerResource_SetCustomTeamAssignment(self.0, iPlayerID, iTeamAssignment) } }
    /// VScript: `CDOTA_PlayerResource:SetHasRandomed` (`server`)
    pub fn set_has_randomed(self, iPlayerID: i32) { unsafe { raw::dota_m_CDOTA_PlayerResource_SetHasRandomed(self.0, iPlayerID) } }
    /// VScript: `CDOTA_PlayerResource:SetLastBuybackTime` (`server`)
    pub fn set_last_buyback_time(self, iPlayerID: i32, flLastBuybackTime: f32) { unsafe { raw::dota_m_CDOTA_PlayerResource_SetLastBuybackTime(self.0, iPlayerID, flLastBuybackTime) } }
    /// VScript: `CDOTA_PlayerResource:SetUnitShareMaskForPlayer` (`server`)
    pub fn set_unit_share_mask_for_player(self, nPlayerID: i32, nOtherPlayerID: i32, nFlag: i32, bState: bool) { unsafe { raw::dota_m_CDOTA_PlayerResource_SetUnitShareMaskForPlayer(self.0, nPlayerID, nOtherPlayerID, nFlag, if bState { 1 } else { 0 }) } }
    /// VScript: `CDOTA_PlayerResource:UpdateTeamSlot` (`server`)
    pub fn update_team_slot(self, iPlayerID: i32, iTeamNumber: i32, desiredSlot: i32) { unsafe { raw::dota_m_CDOTA_PlayerResource_UpdateTeamSlot(self.0, iPlayerID, iTeamNumber, desiredSlot) } }
    /// VScript: `CDOTA_PlayerResource:WhoSelectedHero` (`server`)
    pub fn who_selected_hero(self, pHeroFilename: &str, bIgnoreUnrevealedPick: bool) -> i32 { unsafe { raw::dota_m_CDOTA_PlayerResource_WhoSelectedHero(self.0, pHeroFilename.as_ptr(), pHeroFilename.len(), if bIgnoreUnrevealedPick { 1 } else { 0 }) } }
    /// Returns whether the obstruction is currently active.
    ///
    /// VScript: `CDOTA_SimpleObstruction:IsEnabled` (`server`)
    pub fn is_enabled(self) -> bool { unsafe { raw::dota_m_CDOTA_SimpleObstruction_IsEnabled(self.0) != 0 } }
    /// Enable or disable the obstruction.
    ///
    /// VScript: `CDOTA_SimpleObstruction:SetEnabled` (`server`)
    pub fn set_enabled(self, bEnabled: bool, bForce: bool) { unsafe { raw::dota_m_CDOTA_SimpleObstruction_SetEnabled(self.0, if bEnabled { 1 } else { 0 }, if bForce { 1 } else { 0 }) } }
    /// Respawn the courier.
    ///
    /// VScript: `CDOTA_Unit_Courier:RespawnCourier` (`server`)
    pub fn respawn_courier(self) { unsafe { raw::dota_m_CDOTA_Unit_Courier_RespawnCourier(self.0) } }
    /// Upgrade the courier ( int param ) times.
    ///
    /// VScript: `CDOTA_Unit_Courier:UpgradeCourier` (`server`)
    pub fn upgrade_courier(self, iLevel: i32) { unsafe { raw::dota_m_CDOTA_Unit_Courier_UpgradeCourier(self.0, iLevel) } }
    /// Determines whether response criteria is matched on server or client.
    ///
    /// VScript: `CDOTA_Unit_CustomGameAnnouncer:SetServerAuthoritative` (`server`)
    pub fn set_server_authoritative(self, bIsServerAuthoritative: bool) { unsafe { raw::dota_m_CDOTA_Unit_CustomGameAnnouncer_SetServerAuthoritative(self.0, if bIsServerAuthoritative { 1 } else { 0 }) } }
    /// Is the Nian horn?
    ///
    /// VScript: `CDOTA_Unit_Nian:GetHorn` (`server`)
    pub fn get_horn(self) -> Entity { Entity(unsafe { raw::dota_m_CDOTA_Unit_Nian_GetHorn(self.0) }) }
    /// Is the Nian's tail broken?
    ///
    /// VScript: `CDOTA_Unit_Nian:GetTail` (`server`)
    pub fn get_tail(self) -> Entity { Entity(unsafe { raw::dota_m_CDOTA_Unit_Nian_GetTail(self.0) }) }
    /// Is the Nian's horn broken?
    ///
    /// VScript: `CDOTA_Unit_Nian:IsHornAlive` (`server`)
    pub fn is_horn_alive(self) -> bool { unsafe { raw::dota_m_CDOTA_Unit_Nian_IsHornAlive(self.0) != 0 } }
    /// Is the Nian's tail broken?
    ///
    /// VScript: `CDOTA_Unit_Nian:IsTailAlive` (`server`)
    pub fn is_tail_alive(self) -> bool { unsafe { raw::dota_m_CDOTA_Unit_Nian_IsTailAlive(self.0) != 0 } }
    /// Draws a world-space axis-aligned box. Specify bounds in world space.
    ///
    /// VScript: `CDebugOverlayScriptHelper:Box` (`both`)
    pub fn _box(self, arg1: Vec3, arg2: Vec3, arg3: i32, arg4: i32, arg5: i32, arg6: i32, arg7: bool, arg8: f32) { unsafe { raw::dota_m_CDebugOverlayScriptHelper_Box(self.0, arg1.x, arg1.y, arg1.z, arg2.x, arg2.y, arg2.z, arg3, arg4, arg5, arg6, if arg7 { 1 } else { 0 }, arg8) } }
    /// Draws a circle oriented to the screen. Specify center in world space.
    ///
    /// VScript: `CDebugOverlayScriptHelper:CircleScreenOriented` (`both`)
    pub fn circle_screen_oriented(self, arg1: Vec3, arg2: f32, arg3: i32, arg4: i32, arg5: i32, arg6: i32, arg7: bool, arg8: f32) { unsafe { raw::dota_m_CDebugOverlayScriptHelper_CircleScreenOriented(self.0, arg1.x, arg1.y, arg1.z, arg2, arg3, arg4, arg5, arg6, if arg7 { 1 } else { 0 }, arg8) } }
    /// Draws a wireframe cone. Specify endpoint and direction in world space.
    ///
    /// VScript: `CDebugOverlayScriptHelper:Cone` (`both`)
    pub fn cone(self, arg1: Vec3, arg2: Vec3, arg3: f32, arg4: f32, arg5: i32, arg6: i32, arg7: i32, arg8: i32, arg9: bool, arg10: f32) { unsafe { raw::dota_m_CDebugOverlayScriptHelper_Cone(self.0, arg1.x, arg1.y, arg1.z, arg2.x, arg2.y, arg2.z, arg3, arg4, arg5, arg6, arg7, arg8, if arg9 { 1 } else { 0 }, arg10) } }
    /// Draws a screen-aligned cross. Specify origin in world space.
    ///
    /// VScript: `CDebugOverlayScriptHelper:Cross` (`both`)
    pub fn cross(self, arg1: Vec3, arg2: f32, arg3: i32, arg4: i32, arg5: i32, arg6: i32, arg7: bool, arg8: f32) { unsafe { raw::dota_m_CDebugOverlayScriptHelper_Cross(self.0, arg1.x, arg1.y, arg1.z, arg2, arg3, arg4, arg5, arg6, if arg7 { 1 } else { 0 }, arg8) } }
    /// Draws a world-aligned cross. Specify origin in world space.
    ///
    /// VScript: `CDebugOverlayScriptHelper:Cross3D` (`both`)
    pub fn cross3_d(self, arg1: Vec3, arg2: f32, arg3: i32, arg4: i32, arg5: i32, arg6: i32, arg7: bool, arg8: f32) { unsafe { raw::dota_m_CDebugOverlayScriptHelper_Cross3D(self.0, arg1.x, arg1.y, arg1.z, arg2, arg3, arg4, arg5, arg6, if arg7 { 1 } else { 0 }, arg8) } }
    /// Draws a dashed line. Specify endpoints in world space.
    ///
    /// VScript: `CDebugOverlayScriptHelper:DrawTickMarkedLine` (`both`)
    pub fn draw_tick_marked_line(self, arg1: Vec3, arg2: Vec3, arg3: f32, arg4: i32, arg5: i32, arg6: i32, arg7: i32, arg8: i32, arg9: bool, arg10: f32) { unsafe { raw::dota_m_CDebugOverlayScriptHelper_DrawTickMarkedLine(self.0, arg1.x, arg1.y, arg1.z, arg2.x, arg2.y, arg2.z, arg3, arg4, arg5, arg6, arg7, arg8, if arg9 { 1 } else { 0 }, arg10) } }
    /// Draws the attachments of the entity.
    ///
    /// VScript: `CDebugOverlayScriptHelper:EntityAttachments` (`both`)
    pub fn entity_attachments(self, arg1: Entity, arg2: f32, arg3: f32) { unsafe { raw::dota_m_CDebugOverlayScriptHelper_EntityAttachments(self.0, arg1.0, arg2, arg3) } }
    /// Draws the axis of the entity origin.
    ///
    /// VScript: `CDebugOverlayScriptHelper:EntityAxis` (`both`)
    pub fn entity_axis(self, arg1: Entity, arg2: f32, arg3: bool, arg4: f32) { unsafe { raw::dota_m_CDebugOverlayScriptHelper_EntityAxis(self.0, arg1.0, arg2, if arg3 { 1 } else { 0 }, arg4) } }
    /// Draws bounds of an entity.
    ///
    /// VScript: `CDebugOverlayScriptHelper:EntityBounds` (`both`)
    pub fn entity_bounds(self, arg1: Entity, arg2: i32, arg3: i32, arg4: i32, arg5: i32, arg6: bool, arg7: f32) { unsafe { raw::dota_m_CDebugOverlayScriptHelper_EntityBounds(self.0, arg1.0, arg2, arg3, arg4, arg5, if arg6 { 1 } else { 0 }, arg7) } }
    /// Draws the skeleton of the entity.
    ///
    /// VScript: `CDebugOverlayScriptHelper:EntitySkeleton` (`both`)
    pub fn entity_skeleton(self, arg1: Entity, arg2: f32) { unsafe { raw::dota_m_CDebugOverlayScriptHelper_EntitySkeleton(self.0, arg1.0, arg2) } }
    /// Draws text on an entity.
    ///
    /// VScript: `CDebugOverlayScriptHelper:EntityText` (`both`)
    pub fn entity_text(self, arg1: Entity, arg2: i32, arg3: &str, arg4: i32, arg5: i32, arg6: i32, arg7: i32, arg8: f32) { unsafe { raw::dota_m_CDebugOverlayScriptHelper_EntityText(self.0, arg1.0, arg2, arg3.as_ptr(), arg3.len(), arg4, arg5, arg6, arg7, arg8) } }
    /// Draws a horizontal arrow. Specify endpoints in world space.
    ///
    /// VScript: `CDebugOverlayScriptHelper:HorzArrow` (`both`)
    pub fn horz_arrow(self, arg1: Vec3, arg2: Vec3, arg3: f32, arg4: i32, arg5: i32, arg6: i32, arg7: i32, arg8: bool, arg9: f32) { unsafe { raw::dota_m_CDebugOverlayScriptHelper_HorzArrow(self.0, arg1.x, arg1.y, arg1.z, arg2.x, arg2.y, arg2.z, arg3, arg4, arg5, arg6, arg7, if arg8 { 1 } else { 0 }, arg9) } }
    /// Draws a line between two points.
    ///
    /// VScript: `CDebugOverlayScriptHelper:Line` (`both`)
    pub fn line(self, arg1: Vec3, arg2: Vec3, arg3: i32, arg4: i32, arg5: i32, arg6: i32, arg7: bool, arg8: f32) { unsafe { raw::dota_m_CDebugOverlayScriptHelper_Line(self.0, arg1.x, arg1.y, arg1.z, arg2.x, arg2.y, arg2.z, arg3, arg4, arg5, arg6, if arg7 { 1 } else { 0 }, arg8) } }
    /// Pops the identifier used to group overlays. Overlays marked with this identifier can be deleted in a big batch.
    ///
    /// VScript: `CDebugOverlayScriptHelper:PopDebugOverlayScope` (`both`)
    pub fn pop_debug_overlay_scope(self) { unsafe { raw::dota_m_CDebugOverlayScriptHelper_PopDebugOverlayScope(self.0) } }
    /// Draws a solid cone. Specify endpoint and direction in world space.
    ///
    /// VScript: `CDebugOverlayScriptHelper:SolidCone` (`both`)
    pub fn solid_cone(self, arg1: Vec3, arg2: Vec3, arg3: f32, arg4: f32, arg5: i32, arg6: i32, arg7: i32, arg8: i32, arg9: bool, arg10: f32) { unsafe { raw::dota_m_CDebugOverlayScriptHelper_SolidCone(self.0, arg1.x, arg1.y, arg1.z, arg2.x, arg2.y, arg2.z, arg3, arg4, arg5, arg6, arg7, arg8, if arg9 { 1 } else { 0 }, arg10) } }
    /// Draws a wireframe sphere. Specify center in world space.
    ///
    /// VScript: `CDebugOverlayScriptHelper:Sphere` (`both`)
    pub fn sphere(self, arg1: Vec3, arg2: f32, arg3: i32, arg4: i32, arg5: i32, arg6: i32, arg7: bool, arg8: f32) { unsafe { raw::dota_m_CDebugOverlayScriptHelper_Sphere(self.0, arg1.x, arg1.y, arg1.z, arg2, arg3, arg4, arg5, arg6, if arg7 { 1 } else { 0 }, arg8) } }
    /// Draws 2D text. Specify origin in world space.
    ///
    /// VScript: `CDebugOverlayScriptHelper:Text` (`both`)
    pub fn text(self, arg1: Vec3, arg2: i32, arg3: &str, arg4: f32, arg5: i32, arg6: i32, arg7: i32, arg8: i32, arg9: f32) { unsafe { raw::dota_m_CDebugOverlayScriptHelper_Text(self.0, arg1.x, arg1.y, arg1.z, arg2, arg3.as_ptr(), arg3.len(), arg4, arg5, arg6, arg7, arg8, arg9) } }
    /// Draws a filled triangle. Specify vertices in world space.
    ///
    /// VScript: `CDebugOverlayScriptHelper:Triangle` (`both`)
    pub fn triangle(self, arg1: Vec3, arg2: Vec3, arg3: Vec3, arg4: i32, arg5: i32, arg6: i32, arg7: i32, arg8: bool, arg9: f32) { unsafe { raw::dota_m_CDebugOverlayScriptHelper_Triangle(self.0, arg1.x, arg1.y, arg1.z, arg2.x, arg2.y, arg2.z, arg3.x, arg3.y, arg3.z, arg4, arg5, arg6, arg7, if arg8 { 1 } else { 0 }, arg9) } }
    /// Draws a vertical arrow. Specify endpoints in world space.
    ///
    /// VScript: `CDebugOverlayScriptHelper:VertArrow` (`both`)
    pub fn vert_arrow(self, arg1: Vec3, arg2: Vec3, arg3: f32, arg4: i32, arg5: i32, arg6: i32, arg7: i32, arg8: bool, arg9: f32) { unsafe { raw::dota_m_CDebugOverlayScriptHelper_VertArrow(self.0, arg1.x, arg1.y, arg1.z, arg2.x, arg2.y, arg2.z, arg3, arg4, arg5, arg6, arg7, if arg8 { 1 } else { 0 }, arg9) } }
    /// Draws a arrow associated with a specific yaw. Specify endpoints in world space.
    ///
    /// VScript: `CDebugOverlayScriptHelper:YawArrow` (`both`)
    pub fn yaw_arrow(self, arg1: Vec3, arg2: f32, arg3: f32, arg4: f32, arg5: i32, arg6: i32, arg7: i32, arg8: i32, arg9: bool, arg10: f32) { unsafe { raw::dota_m_CDebugOverlayScriptHelper_YawArrow(self.0, arg1.x, arg1.y, arg1.z, arg2, arg3, arg4, arg5, arg6, arg7, arg8, if arg9 { 1 } else { 0 }, arg10) } }
    /// Add a subquest to this quest.
    ///
    /// VScript: `CDotaQuest:AddSubquest` (`server`)
    pub fn add_subquest(self, hSubquest: Entity) { unsafe { raw::dota_m_CDotaQuest_AddSubquest(self.0, hSubquest.0) } }
    /// Finds a subquest from this quest by index.
    ///
    /// VScript: `CDotaQuest:GetSubquest` (`server`)
    pub fn get_subquest(self, nIndex: i32) -> Entity { Entity(unsafe { raw::dota_m_CDotaQuest_GetSubquest(self.0, nIndex) }) }
    /// Finds a subquest from this quest by name.
    ///
    /// VScript: `CDotaQuest:GetSubquestByName` (`server`)
    pub fn get_subquest_by_name(self, pszName: &str) -> Entity { Entity(unsafe { raw::dota_m_CDotaQuest_GetSubquestByName(self.0, pszName.as_ptr(), pszName.len()) }) }
    /// Remove a subquest from this quest.
    ///
    /// VScript: `CDotaQuest:RemoveSubquest` (`server`)
    pub fn remove_subquest(self, hSubquest: Entity) { unsafe { raw::dota_m_CDotaQuest_RemoveSubquest(self.0, hSubquest.0) } }
    /// Set the text replace string for this quest.
    ///
    /// VScript: `CDotaQuest:SetTextReplaceString` (`server`)
    pub fn set_text_replace_string(self, pszString: &str) { unsafe { raw::dota_m_CDotaQuest_SetTextReplaceString(self.0, pszString.as_ptr(), pszString.len()) } }
    /// Set a quest value.
    ///
    /// VScript: `CDotaQuest:SetTextReplaceValue` (`server`)
    pub fn set_text_replace_value(self, valueSlot: i32, value: i32) { unsafe { raw::dota_m_CDotaQuest_SetTextReplaceValue(self.0, valueSlot, value) } }
    /// Mark this subquest complete.
    ///
    /// VScript: `CDotaSubquestBase:CompleteSubquest` (`server`)
    pub fn complete_subquest(self) { unsafe { raw::dota_m_CDotaSubquestBase_CompleteSubquest(self.0) } }
    /// VScript: `CDotaTutorialNPCBlocker:SetOtherBlocker` (`server`)
    pub fn set_other_blocker(self, hBlocker: Entity) { unsafe { raw::dota_m_CDotaTutorialNPCBlocker_SetOtherBlocker(self.0, hBlocker.0) } }
    /// Creates an entity by classname.
    ///
    /// VScript: `CEntities:CreateByClassname` (`server`)
    pub fn create_by_classname(self, arg1: &str) -> Entity { Entity(unsafe { raw::dota_m_CEntities_CreateByClassname(self.0, arg1.as_ptr(), arg1.len()) }) }
    /// Find entities by class name. Pass 'null' to start an iteration, or reference to a previously found entity to continue a search.
    ///
    /// VScript: `CEntities:FindByClassname` (`server`)
    pub fn find_by_classname(self, arg1: Entity, arg2: &str) -> Entity { Entity(unsafe { raw::dota_m_CEntities_FindByClassname(self.0, arg1.0, arg2.as_ptr(), arg2.len()) }) }
    /// Find entities by model name. Pass 'null' to start an iteration, or reference to a previously found entity to continue a search.
    ///
    /// VScript: `CEntities:FindByModel` (`server`)
    pub fn find_by_model(self, arg1: Entity, arg2: &str) -> Entity { Entity(unsafe { raw::dota_m_CEntities_FindByModel(self.0, arg1.0, arg2.as_ptr(), arg2.len()) }) }
    /// Find entities by name. Pass 'null' to start an iteration, or reference to a previously found entity to continue a search.
    ///
    /// VScript: `CEntities:FindByName` (`server`)
    pub fn find_by_name(self, arg1: Entity, arg2: &str) -> Entity { Entity(unsafe { raw::dota_m_CEntities_FindByName(self.0, arg1.0, arg2.as_ptr(), arg2.len()) }) }
    /// Find entities by targetname. Pass 'null' to start an iteration, or reference to a previously found entity to continue a search.
    ///
    /// VScript: `CEntities:FindByTarget` (`server`)
    pub fn find_by_target(self, arg1: Entity, arg2: &str) -> Entity { Entity(unsafe { raw::dota_m_CEntities_FindByTarget(self.0, arg1.0, arg2.as_ptr(), arg2.len()) }) }
    /// Begin an iteration over the list of entities.
    ///
    /// VScript: `CEntities:First` (`both`)
    pub fn first(self) -> Entity { Entity(unsafe { raw::dota_m_CEntities_First(self.0) }) }
    /// Get the local player controller (backcompat).
    ///
    /// VScript: `CEntities:GetLocalPlayer` (`both`)
    pub fn get_local_player(self) -> Entity { Entity(unsafe { raw::dota_m_CEntities_GetLocalPlayer(self.0) }) }
    /// Get the local player controller.
    ///
    /// VScript: `CEntities:GetLocalPlayerController` (`both`)
    pub fn get_local_player_controller(self) -> Entity { Entity(unsafe { raw::dota_m_CEntities_GetLocalPlayerController(self.0) }) }
    /// Get the local player pawn.
    ///
    /// VScript: `CEntities:GetLocalPlayerPawn` (`both`)
    pub fn get_local_player_pawn(self) -> Entity { Entity(unsafe { raw::dota_m_CEntities_GetLocalPlayerPawn(self.0) }) }
    /// Continue an iteration over the list of entities, providing reference to a previously found entity.
    ///
    /// VScript: `CEntities:Next` (`both`)
    pub fn next(self, arg1: Entity) -> Entity { Entity(unsafe { raw::dota_m_CEntities_Next(self.0, arg1.0) }) }
    /// Adds an I/O connection that will call the named function on this entity when the specified output fires.
    ///
    /// VScript: `CEntityInstance:ConnectOutput` (`both`)
    pub fn connect_output(self, arg1: &str, arg2: &str) { unsafe { raw::dota_m_CEntityInstance_ConnectOutput(self.0, arg1.as_ptr(), arg1.len(), arg2.as_ptr(), arg2.len()) } }
    /// Removes a connected script function from an I/O event on this entity.
    ///
    /// VScript: `CEntityInstance:DisconnectOutput` (`both`)
    pub fn disconnect_output(self, arg1: &str, arg2: &str) { unsafe { raw::dota_m_CEntityInstance_DisconnectOutput(self.0, arg1.as_ptr(), arg1.len(), arg2.as_ptr(), arg2.len()) } }
    /// Removes a connected script function from an I/O event on the passed entity.
    ///
    /// VScript: `CEntityInstance:DisconnectRedirectedOutput` (`both`)
    pub fn disconnect_redirected_output(self, arg1: &str, arg2: &str, arg3: Entity) { unsafe { raw::dota_m_CEntityInstance_DisconnectRedirectedOutput(self.0, arg1.as_ptr(), arg1.len(), arg2.as_ptr(), arg2.len(), arg3.0) } }
    /// Get the entity as an EHANDLE.
    ///
    /// VScript: `CEntityInstance:GetEntityHandle` (`both`)
    pub fn get_entity_handle(self) -> Entity { Entity(unsafe { raw::dota_m_CEntityInstance_GetEntityHandle(self.0) }) }
    /// VScript: `CEntityInstance:GetEntityIndex` (`both`)
    pub fn get_entity_index(self) -> i32 { unsafe { raw::dota_m_CEntityInstance_GetEntityIndex(self.0) } }
    /// Get Integer Attribute.
    ///
    /// VScript: `CEntityInstance:GetIntAttr` (`both`)
    pub fn get_int_attr(self, arg1: &str) -> i32 { unsafe { raw::dota_m_CEntityInstance_GetIntAttr(self.0, arg1.as_ptr(), arg1.len()) } }
    /// Retrieve, creating if necessary, the private per-instance script-side data associated with an entity.
    ///
    /// VScript: `CEntityInstance:GetOrCreatePrivateScriptScope` (`both`)
    pub fn get_or_create_private_script_scope(self) -> Entity { Entity(unsafe { raw::dota_m_CEntityInstance_GetOrCreatePrivateScriptScope(self.0) }) }
    /// Retrieve, creating if necessary, the public script-side data associated with an entity.
    ///
    /// VScript: `CEntityInstance:GetOrCreatePublicScriptScope` (`both`)
    pub fn get_or_create_public_script_scope(self) -> Entity { Entity(unsafe { raw::dota_m_CEntityInstance_GetOrCreatePublicScriptScope(self.0) }) }
    /// Retrieve the private per-instance script-side data associated with an entity.
    ///
    /// VScript: `CEntityInstance:GetPrivateScriptScope` (`both`)
    pub fn get_private_script_scope(self) -> Entity { Entity(unsafe { raw::dota_m_CEntityInstance_GetPrivateScriptScope(self.0) }) }
    /// Retrieve the public script-side data associated with an entity.
    ///
    /// VScript: `CEntityInstance:GetPublicScriptScope` (`both`)
    pub fn get_public_script_scope(self) -> Entity { Entity(unsafe { raw::dota_m_CEntityInstance_GetPublicScriptScope(self.0) }) }
    /// Adds an I/O connection that will call the named function on the passed entity when the specified output fires.
    ///
    /// VScript: `CEntityInstance:RedirectOutput` (`both`)
    pub fn redirect_output(self, arg1: &str, arg2: &str, arg3: Entity) { unsafe { raw::dota_m_CEntityInstance_RedirectOutput(self.0, arg1.as_ptr(), arg1.len(), arg2.as_ptr(), arg2.len(), arg3.0) } }
    /// Delete this entity.
    ///
    /// VScript: `CEntityInstance:RemoveSelf` (`both`)
    pub fn remove_self(self) { unsafe { raw::dota_m_CEntityInstance_RemoveSelf(self.0) } }
    /// Set Integer Attribute.
    ///
    /// VScript: `CEntityInstance:SetIntAttr` (`both`)
    pub fn set_int_attr(self, arg1: &str, arg2: i32) { unsafe { raw::dota_m_CEntityInstance_SetIntAttr(self.0, arg1.as_ptr(), arg1.len(), arg2) } }
    /// Create an entity at the location of the maker.
    ///
    /// VScript: `CEnvEntityMaker:SpawnEntity` (`server`)
    pub fn spawn_entity(self) { unsafe { raw::dota_m_CEnvEntityMaker_SpawnEntity(self.0) } }
    /// Create an entity at the location of a specified entity instance.
    ///
    /// VScript: `CEnvEntityMaker:SpawnEntityAtEntityOrigin` (`server`)
    pub fn spawn_entity_at_entity_origin(self, hEntity: Entity) { unsafe { raw::dota_m_CEnvEntityMaker_SpawnEntityAtEntityOrigin(self.0, hEntity.0) } }
    /// Create an entity at the location of a named entity.
    ///
    /// VScript: `CEnvEntityMaker:SpawnEntityAtNamedEntityOrigin` (`server`)
    pub fn spawn_entity_at_named_entity_origin(self, pszName: &str) { unsafe { raw::dota_m_CEnvEntityMaker_SpawnEntityAtNamedEntityOrigin(self.0, pszName.as_ptr(), pszName.len()) } }
    /// Sets or clears a blocker rectangle.
    ///
    /// VScript: `CFoWBlockerRegion:AddRectangularBlocker` (`server`)
    pub fn add_rectangular_blocker(self, vMins: Vec3, vMaxs: Vec3, bClearRegion: bool) { unsafe { raw::dota_m_CFoWBlockerRegion_AddRectangularBlocker(self.0, vMins.x, vMins.y, vMins.z, vMaxs.x, vMaxs.y, vMaxs.z, if bClearRegion { 1 } else { 0 }) } }
    /// Sets or clears a blocker rectangle outline.
    ///
    /// VScript: `CFoWBlockerRegion:AddRectangularOutlineBlocker` (`server`)
    pub fn add_rectangular_outline_blocker(self, vMins: Vec3, vMaxs: Vec3, bClearRegion: bool) { unsafe { raw::dota_m_CFoWBlockerRegion_AddRectangularOutlineBlocker(self.0, vMins.x, vMins.y, vMins.z, vMaxs.x, vMaxs.y, vMaxs.z, if bClearRegion { 1 } else { 0 }) } }
    /// Hides this layer.
    ///
    /// VScript: `CInfoWorldLayer:HideWorldLayer` (`both`)
    pub fn hide_world_layer(self) { unsafe { raw::dota_m_CInfoWorldLayer_HideWorldLayer(self.0) } }
    /// Shows this layer.
    ///
    /// VScript: `CInfoWorldLayer:ShowWorldLayer` (`both`)
    pub fn show_world_layer(self) { unsafe { raw::dota_m_CInfoWorldLayer_ShowWorldLayer(self.0) } }
    /// Add an output.
    ///
    /// VScript: `CNativeOutputs:AddOutput` (`both`)
    pub fn add_output(self, arg1: &str, arg2: &str) { unsafe { raw::dota_m_CNativeOutputs_AddOutput(self.0, arg1.as_ptr(), arg1.len(), arg2.as_ptr(), arg2.len()) } }
    /// Initialize with number of outputs.
    ///
    /// VScript: `CNativeOutputs:Init` (`both`)
    pub fn init(self, arg1: i32) { unsafe { raw::dota_m_CNativeOutputs_Init(self.0, arg1) } }
    /// Disable motion for the prop.
    ///
    /// VScript: `CPhysicsProp:DisableMotion` (`server`)
    pub fn disable_motion(self) { unsafe { raw::dota_m_CPhysicsProp_DisableMotion(self.0) } }
    /// Enable motion for the prop.
    ///
    /// VScript: `CPhysicsProp:EnableMotion` (`server`)
    pub fn enable_motion(self) { unsafe { raw::dota_m_CPhysicsProp_EnableMotion(self.0) } }
    /// Tells the panel to accept user input.
    ///
    /// VScript: `CPointClientUIWorldPanel:AcceptUserInput` (`server`)
    pub fn accept_user_input(self) { unsafe { raw::dota_m_CPointClientUIWorldPanel_AcceptUserInput(self.0) } }
    /// Adds CSS class(es) to the panel.
    ///
    /// VScript: `CPointClientUIWorldPanel:AddCSSClasses` (`server`)
    pub fn add_css_classes(self, pszClasses: &str) { unsafe { raw::dota_m_CPointClientUIWorldPanel_AddCSSClasses(self.0, pszClasses.as_ptr(), pszClasses.len()) } }
    /// Tells the panel to ignore user input.
    ///
    /// VScript: `CPointClientUIWorldPanel:IgnoreUserInput` (`server`)
    pub fn ignore_user_input(self) { unsafe { raw::dota_m_CPointClientUIWorldPanel_IgnoreUserInput(self.0) } }
    /// Returns whether this entity is grabbable.
    ///
    /// VScript: `CPointClientUIWorldPanel:IsGrabbable` (`server`)
    pub fn is_grabbable(self) -> bool { unsafe { raw::dota_m_CPointClientUIWorldPanel_IsGrabbable(self.0) != 0 } }
    /// Remove CSS class(es) from the panel.
    ///
    /// VScript: `CPointClientUIWorldPanel:RemoveCSSClasses` (`server`)
    pub fn remove_css_classes(self, pszClasses: &str) { unsafe { raw::dota_m_CPointClientUIWorldPanel_RemoveCSSClasses(self.0, pszClasses.as_ptr(), pszClasses.len()) } }
    /// Deletes any spawn groups that this point_template has spawned. Note: The point_template will not be deleted by this.
    ///
    /// VScript: `CPointTemplate:DeleteCreatedSpawnGroups` (`both`)
    pub fn delete_created_spawn_groups(self) { unsafe { raw::dota_m_CPointTemplate_DeleteCreatedSpawnGroups(self.0) } }
    /// Spawns all of the entities the point_template is pointing at.
    ///
    /// VScript: `CPointTemplate:ForceSpawn` (`both`)
    pub fn force_spawn(self) { unsafe { raw::dota_m_CPointTemplate_ForceSpawn(self.0) } }
    /// Get the list of the most recent spawned entities.
    ///
    /// VScript: `CPointTemplate:GetSpawnedEntities` (`both`)
    pub fn get_spawned_entities(self) -> Entity { Entity(unsafe { raw::dota_m_CPointTemplate_GetSpawnedEntities(self.0) }) }
    /// Set a callback for when the template spawns entities. The spawned entities will be passed in as an array.
    ///
    /// VScript: `CPointTemplate:SetSpawnCallback` (`both`)
    pub fn set_spawn_callback(self, hCallbackFunc: Entity, hCallbackScope: Entity) { unsafe { raw::dota_m_CPointTemplate_SetSpawnCallback(self.0, hCallbackFunc.0, hCallbackScope.0) } }
    /// Set the message on this entity.
    ///
    /// VScript: `CPointWorldText:SetMessage` (`both`)
    pub fn set_message(self, pMessage: &str) { unsafe { raw::dota_m_CPointWorldText_SetMessage(self.0, pMessage.as_ptr(), pMessage.len()) } }
    /// Adds a team (by index) to the broadcast list.
    ///
    /// VScript: `CSceneEntity:AddBroadcastTeamTarget` (`server`)
    pub fn add_broadcast_team_target(self, arg1: i32) { unsafe { raw::dota_m_CSceneEntity_AddBroadcastTeamTarget(self.0, arg1) } }
    /// Cancel scene playback.
    ///
    /// VScript: `CSceneEntity:Cancel` (`server`)
    pub fn cancel(self) { unsafe { raw::dota_m_CSceneEntity_Cancel(self.0) } }
    /// Returns length of this scene in seconds.
    ///
    /// VScript: `CSceneEntity:EstimateLength` (`server`)
    pub fn estimate_length(self) -> f32 { unsafe { raw::dota_m_CSceneEntity_EstimateLength(self.0) } }
    /// Given an entity reference, such as !target, get actual entity from scene object.
    ///
    /// VScript: `CSceneEntity:FindNamedEntity` (`server`)
    pub fn find_named_entity(self, arg1: &str) -> Entity { Entity(unsafe { raw::dota_m_CSceneEntity_FindNamedEntity(self.0, arg1.as_ptr(), arg1.len()) }) }
    /// If this scene is currently paused.
    ///
    /// VScript: `CSceneEntity:IsPaused` (`server`)
    pub fn is_paused(self) -> bool { unsafe { raw::dota_m_CSceneEntity_IsPaused(self.0) != 0 } }
    /// If this scene is currently playing.
    ///
    /// VScript: `CSceneEntity:IsPlayingBack` (`server`)
    pub fn is_playing_back(self) -> bool { unsafe { raw::dota_m_CSceneEntity_IsPlayingBack(self.0) != 0 } }
    /// Removes a team (by index) from the broadcast list.
    ///
    /// VScript: `CSceneEntity:RemoveBroadcastTeamTarget` (`server`)
    pub fn remove_broadcast_team_target(self, arg1: i32) { unsafe { raw::dota_m_CSceneEntity_RemoveBroadcastTeamTarget(self.0, arg1) } }
    /// Start scene playback, takes activatorEntity as param.
    ///
    /// VScript: `CSceneEntity:Start` (`server`)
    pub fn start(self, arg1: Entity) { unsafe { raw::dota_m_CSceneEntity_Start(self.0, arg1.0) } }
    /// Get the Nth hero in the Hero List.
    ///
    /// VScript: `CScriptHeroList:GetHero` (`server`)
    pub fn get_hero(self, arg1: i32) -> Entity { Entity(unsafe { raw::dota_m_CScriptHeroList_GetHero(self.0, arg1) }) }
    /// Returns the number of heroes in the world.
    ///
    /// VScript: `CScriptHeroList:GetHeroCount` (`server`)
    pub fn get_hero_count(self) -> i32 { unsafe { raw::dota_m_CScriptHeroList_GetHeroCount(self.0) } }
    /// Creates a new particle effect.
    ///
    /// VScript: `CScriptParticleManager:CreateParticle` (`both`)
    pub fn create_particle(self, arg1: &str, arg2: i32, arg3: Entity) -> i32 { unsafe { raw::dota_m_CScriptParticleManager_CreateParticle(self.0, arg1.as_ptr(), arg1.len(), arg2, arg3.0) } }
    /// Creates a new particle effect that only plays for the specified player.
    ///
    /// VScript: `CScriptParticleManager:CreateParticleForPlayer` (`both`)
    pub fn create_particle_for_player(self, arg1: &str, arg2: i32, arg3: Entity, arg4: Entity) -> i32 { unsafe { raw::dota_m_CScriptParticleManager_CreateParticleForPlayer(self.0, arg1.as_ptr(), arg1.len(), arg2, arg3.0, arg4.0) } }
    /// Creates a new particle effect that only plays for the specified team.
    ///
    /// VScript: `CScriptParticleManager:CreateParticleForTeam` (`both`)
    pub fn create_particle_for_team(self, arg1: &str, arg2: i32, arg3: Entity, arg4: i32) -> i32 { unsafe { raw::dota_m_CScriptParticleManager_CreateParticleForTeam(self.0, arg1.as_ptr(), arg1.len(), arg2, arg3.0, arg4) } }
    /// Destroy a particle, if bDestroyImmediately destroy it without playing end caps.
    ///
    /// VScript: `CScriptParticleManager:DestroyParticle` (`both`)
    pub fn destroy_particle(self, arg1: i32, arg2: bool) { unsafe { raw::dota_m_CScriptParticleManager_DestroyParticle(self.0, arg1, if arg2 { 1 } else { 0 }) } }
    /// Frees the specified particle index.
    ///
    /// VScript: `CScriptParticleManager:ReleaseParticleIndex` (`both`)
    pub fn release_particle_index(self, arg1: i32) { unsafe { raw::dota_m_CScriptParticleManager_ReleaseParticleIndex(self.0, arg1) } }
    /// VScript: `CScriptParticleManager:SetParticleAlwaysSimulate` (`both`)
    pub fn set_particle_always_simulate(self, arg1: i32) { unsafe { raw::dota_m_CScriptParticleManager_SetParticleAlwaysSimulate(self.0, arg1) } }
    /// Set the control point data for a control on a particle effect.
    ///
    /// VScript: `CScriptParticleManager:SetParticleControl` (`both`)
    pub fn set_particle_control(self, arg1: i32, arg2: i32, arg3: Vec3) { unsafe { raw::dota_m_CScriptParticleManager_SetParticleControl(self.0, arg1, arg2, arg3.x, arg3.y, arg3.z) } }
    /// [OBSOLETE - Use SetParticleControlTransformForward] (int nFXIndex, int nPoint, vForward).
    ///
    /// VScript: `CScriptParticleManager:SetParticleControlForward` (`both`)
    pub fn set_particle_control_forward(self, int_nFXIndex: i32, int_nPoint: i32, vForward: Vec3) { unsafe { raw::dota_m_CScriptParticleManager_SetParticleControlForward(self.0, int_nFXIndex, int_nPoint, vForward.x, vForward.y, vForward.z) } }
    /// [OBSOLETE - Use SetParticleControlTransform] (int nFXIndex, int nPoint, vForward, vRight, vUp) - Set the orientation for a control on a particle effect (NOTE: This is left handed -- bad!!).
    ///
    /// VScript: `CScriptParticleManager:SetParticleControlOrientation` (`both`)
    pub fn set_particle_control_orientation(self, arg1: i32, arg2: i32, arg3: Vec3, arg4: Vec3, arg5: Vec3) { unsafe { raw::dota_m_CScriptParticleManager_SetParticleControlOrientation(self.0, arg1, arg2, arg3.x, arg3.y, arg3.z, arg4.x, arg4.y, arg4.z, arg5.x, arg5.y, arg5.z) } }
    /// [OBSOLETE - Use SetParticleControlTransform] (int nFXIndex, int nPoint, Vector vecForward, Vector vecLeft, Vector vecUp) - Set the orientation for a control on a particle effect.
    ///
    /// VScript: `CScriptParticleManager:SetParticleControlOrientationFLU` (`both`)
    pub fn set_particle_control_orientation_flu(self, arg1: i32, arg2: i32, arg3: Vec3, arg4: Vec3, arg5: Vec3) { unsafe { raw::dota_m_CScriptParticleManager_SetParticleControlOrientationFLU(self.0, arg1, arg2, arg3.x, arg3.y, arg3.z, arg4.x, arg4.y, arg4.z, arg5.x, arg5.y, arg5.z) } }
    /// VScript: `CScriptParticleManager:SetParticleControlTransform` (`both`)
    pub fn set_particle_control_transform(self, int_nFXIndex: i32, int_nPoint: i32, vOrigin: Vec3, qAngles: Vec3) { unsafe { raw::dota_m_CScriptParticleManager_SetParticleControlTransform(self.0, int_nFXIndex, int_nPoint, vOrigin.x, vOrigin.y, vOrigin.z, qAngles.x, qAngles.y, qAngles.z) } }
    /// VScript: `CScriptParticleManager:SetParticleControlTransformForward` (`both`)
    pub fn set_particle_control_transform_forward(self, int_nFXIndex: i32, int_nPoint: i32, vOrigin: Vec3, vForward: Vec3) { unsafe { raw::dota_m_CScriptParticleManager_SetParticleControlTransformForward(self.0, int_nFXIndex, int_nPoint, vOrigin.x, vOrigin.y, vOrigin.z, vForward.x, vForward.y, vForward.z) } }
    /// VScript: `CScriptParticleManager:SetParticleFoWProperties` (`both`)
    pub fn set_particle_fo_w_properties(self, arg1: i32, arg2: i32, arg3: i32, arg4: f32) { unsafe { raw::dota_m_CScriptParticleManager_SetParticleFoWProperties(self.0, arg1, arg2, arg3, arg4) } }
    /// VScript: `CScriptParticleManager:SetParticleShouldCheckFoW` (`both`)
    pub fn set_particle_should_check_fo_w(self, arg1: i32, arg2: bool) -> bool { unsafe { raw::dota_m_CScriptParticleManager_SetParticleShouldCheckFoW(self.0, arg1, if arg2 { 1 } else { 0 }) != 0 } }
    /// Precaches a specific resource.
    ///
    /// VScript: `CScriptPrecacheContext:AddResource` (`both`)
    pub fn add_resource(self, arg1: &str) { unsafe { raw::dota_m_CScriptPrecacheContext_AddResource(self.0, arg1.as_ptr(), arg1.len()) } }
    /// Returns the player who issued this console command.
    ///
    /// VScript: `Convars:GetCommandClient` (`both`)
    pub fn get_command_client(self) -> Entity { Entity(unsafe { raw::dota_m_Convars_GetCommandClient(self.0) }) }
    /// Returns the DOTA player who issued this console command.
    ///
    /// VScript: `Convars:GetDOTACommandClient` (`both`)
    pub fn get_dota_command_client(self) -> Entity { Entity(unsafe { raw::dota_m_Convars_GetDOTACommandClient(self.0) }) }
    /// Register a console command.
    ///
    /// VScript: `Convars:RegisterCommand` (`both`)
    pub fn register_command(self, arg1: &str, arg2: Entity, arg3: &str, arg4: i32) { unsafe { raw::dota_m_Convars_RegisterCommand(self.0, arg1.as_ptr(), arg1.len(), arg2.0, arg3.as_ptr(), arg3.len(), arg4) } }
    /// Register a new console variable.
    ///
    /// VScript: `Convars:RegisterConvar` (`both`)
    pub fn register_convar(self, arg1: &str, arg2: &str, arg3: &str, arg4: i32) { unsafe { raw::dota_m_Convars_RegisterConvar(self.0, arg1.as_ptr(), arg1.len(), arg2.as_ptr(), arg2.len(), arg3.as_ptr(), arg3.len(), arg4) } }
    /// Sets the value of the convar to the bool.
    ///
    /// VScript: `Convars:SetBool` (`both`)
    pub fn set_bool(self, arg1: &str, arg2: bool) { unsafe { raw::dota_m_Convars_SetBool(self.0, arg1.as_ptr(), arg1.len(), if arg2 { 1 } else { 0 }) } }
    /// Sets the value of the convar to the float.
    ///
    /// VScript: `Convars:SetFloat` (`both`)
    pub fn set_float(self, arg1: &str, arg2: f32) { unsafe { raw::dota_m_Convars_SetFloat(self.0, arg1.as_ptr(), arg1.len(), arg2) } }
    /// Sets the value of the convar to the int.
    ///
    /// VScript: `Convars:SetInt` (`both`)
    pub fn set_int(self, arg1: &str, arg2: i32) { unsafe { raw::dota_m_Convars_SetInt(self.0, arg1.as_ptr(), arg1.len(), arg2) } }
    /// Sets the value of the convar to the string.
    ///
    /// VScript: `Convars:SetStr` (`both`)
    pub fn set_str(self, arg1: &str, arg2: &str) { unsafe { raw::dota_m_Convars_SetStr(self.0, arg1.as_ptr(), arg1.len(), arg2.as_ptr(), arg2.len()) } }
    /// Determine if it is possible to reach the specified end point from the specified start point. bool.
    ///
    /// VScript: `GridNav:CanFindPath` (`server`)
    pub fn can_find_path(self, vStart: Vec3, vEnd: Vec3) -> bool { unsafe { raw::dota_m_GridNav_CanFindPath(self.0, vStart.x, vStart.y, vStart.z, vEnd.x, vEnd.y, vEnd.z) != 0 } }
    /// Find a path between the two points an return the length of the path. If there is not a path between the points the returned value will be -1.
    ///
    /// VScript: `GridNav:FindPathLength` (`server`)
    pub fn find_path_length(self, vStart: Vec3, vEnd: Vec3) -> f32 { unsafe { raw::dota_m_GridNav_FindPathLength(self.0, vStart.x, vStart.y, vStart.z, vEnd.x, vEnd.y, vEnd.z) } }
    /// Get the X position of the center of a given X index.
    ///
    /// VScript: `GridNav:GridPosToWorldCenterX` (`server`)
    pub fn grid_pos_to_world_center_x(self, arg1: i32) -> f32 { unsafe { raw::dota_m_GridNav_GridPosToWorldCenterX(self.0, arg1) } }
    /// Get the Y position of the center of a given Y index.
    ///
    /// VScript: `GridNav:GridPosToWorldCenterY` (`server`)
    pub fn grid_pos_to_world_center_y(self, arg1: i32) -> f32 { unsafe { raw::dota_m_GridNav_GridPosToWorldCenterY(self.0, arg1) } }
    /// Causes all trees in the map to regrow.
    ///
    /// VScript: `GridNav:RegrowAllTrees` (`server`)
    pub fn regrow_all_trees(self) { unsafe { raw::dota_m_GridNav_RegrowAllTrees(self.0) } }
    /// Get the X index of a given world X position.
    ///
    /// VScript: `GridNav:WorldToGridPosX` (`server`)
    pub fn world_to_grid_pos_x(self, arg1: f32) -> i32 { unsafe { raw::dota_m_GridNav_WorldToGridPosX(self.0, arg1) } }
    /// Get the Y index of a given world Y position.
    ///
    /// VScript: `GridNav:WorldToGridPosY` (`server`)
    pub fn world_to_grid_pos_y(self, arg1: f32) -> i32 { unsafe { raw::dota_m_GridNav_WorldToGridPosY(self.0, arg1) } }
    /// Update speed.
    ///
    /// VScript: `ProjectileManager:ChangeTrackingProjectileSpeed` (`server`)
    pub fn change_tracking_projectile_speed(self, arg1: Entity, arg2: i32) { unsafe { raw::dota_m_ProjectileManager_ChangeTrackingProjectileSpeed(self.0, arg1.0, arg2) } }
    /// Creates a linear projectile and returns the projectile ID.
    ///
    /// VScript: `ProjectileManager:CreateLinearProjectile` (`server`)
    pub fn create_linear_projectile(self, arg1: Entity) -> i32 { unsafe { raw::dota_m_ProjectileManager_CreateLinearProjectile(self.0, arg1.0) } }
    /// Creates a tracking projectile.
    ///
    /// VScript: `ProjectileManager:CreateTrackingProjectile` (`server`)
    pub fn create_tracking_projectile(self, arg1: Entity) -> i32 { unsafe { raw::dota_m_ProjectileManager_CreateTrackingProjectile(self.0, arg1.0) } }
    /// Destroys the linear projectile matching the argument ID.
    ///
    /// VScript: `ProjectileManager:DestroyLinearProjectile` (`server`)
    pub fn destroy_linear_projectile(self, arg1: i32) { unsafe { raw::dota_m_ProjectileManager_DestroyLinearProjectile(self.0, arg1) } }
    /// Destroy a tracking projectile early.
    ///
    /// VScript: `ProjectileManager:DestroyTrackingProjectile` (`server`)
    pub fn destroy_tracking_projectile(self, arg1: i32) { unsafe { raw::dota_m_ProjectileManager_DestroyTrackingProjectile(self.0, arg1) } }
    /// Returns current radius of projectile.
    ///
    /// VScript: `ProjectileManager:GetLinearProjectileRadius` (`server`)
    pub fn get_linear_projectile_radius(self, arg1: i32) -> f32 { unsafe { raw::dota_m_ProjectileManager_GetLinearProjectileRadius(self.0, arg1) } }
    /// Returns a vector representing the current velocity of the projectile.
    ///
    /// VScript: `ProjectileManager:GetLinearProjectileVelocity` (`server`)
    pub fn get_linear_projectile_velocity(self, arg1: i32) -> Vec3 { let mut out = [0.0f32; 3]; unsafe { raw::dota_m_ProjectileManager_GetLinearProjectileVelocity(self.0, arg1, out.as_mut_ptr()) }; Vec3::new(out[0], out[1], out[2]) }
    /// Is this a valid projectile?
    ///
    /// VScript: `ProjectileManager:IsValidProjectile` (`server`)
    pub fn is_valid_projectile(self, arg1: i32) -> bool { unsafe { raw::dota_m_ProjectileManager_IsValidProjectile(self.0, arg1) != 0 } }
    /// Makes the specified unit dodge projectiles.
    ///
    /// VScript: `ProjectileManager:ProjectileDodge` (`server`)
    pub fn projectile_dodge(self, arg1: Entity) { unsafe { raw::dota_m_ProjectileManager_ProjectileDodge(self.0, arg1.0) } }
    /// Update velocity.
    ///
    /// VScript: `ProjectileManager:UpdateLinearProjectileDirection` (`server`)
    pub fn update_linear_projectile_direction(self, arg1: i32, arg2: Vec3, arg3: f32) { unsafe { raw::dota_m_ProjectileManager_UpdateLinearProjectileDirection(self.0, arg1, arg2.x, arg2.y, arg2.z, arg3) } }
    /// Is the script connected to the public Steam universe.
    ///
    /// VScript: `SteamInfo:IsPublicUniverse` (`server`)
    pub fn is_public_universe(self) -> bool { unsafe { raw::dota_m_SteamInfo_IsPublicUniverse(self.0) != 0 } }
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
    pub const DAMAGE_TYPE_ABILITY_DEFINED: i32 = 16;
    pub const DAMAGE_TYPE_ALL: i32 = 7;
    pub const DAMAGE_TYPE_HP_REMOVAL: i32 = 8;
    pub const DAMAGE_TYPE_MAGICAL: i32 = 2;
    pub const DAMAGE_TYPE_NONE: i32 = 0;
    pub const DAMAGE_TYPE_PHYSICAL: i32 = 1;
    pub const DAMAGE_TYPE_PURE: i32 = 4;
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
    pub const DOTA_DAMAGE_FLAG_ATTACK_MODIFIER: i32 = 262144;
    pub const DOTA_DAMAGE_FLAG_BYPASSES_ALL_BLOCK: i32 = 524288;
    pub const DOTA_DAMAGE_FLAG_BYPASSES_INVULNERABILITY: i32 = 4;
    pub const DOTA_DAMAGE_FLAG_BYPASSES_PHYSICAL_BLOCK: i32 = 8;
    pub const DOTA_DAMAGE_FLAG_DONT_DISPLAY_DAMAGE_IF_SOURCE_HIDDEN: i32 = 2048;
    pub const DOTA_DAMAGE_FLAG_FORCE_SPELL_AMPLIFICATION: i32 = 65536;
    pub const DOTA_DAMAGE_FLAG_HPLOSS: i32 = 32;
    pub const DOTA_DAMAGE_FLAG_IGNORES_BASE_PHYSICAL_ARMOR: i32 = 16384;
    pub const DOTA_DAMAGE_FLAG_IGNORES_MAGIC_ARMOR: i32 = 1;
    pub const DOTA_DAMAGE_FLAG_IGNORES_PHYSICAL_ARMOR: i32 = 2;
    pub const DOTA_DAMAGE_FLAG_MAGIC_AUTO_ATTACK: i32 = 131072;
    pub const DOTA_DAMAGE_FLAG_NONE: i32 = 0;
    pub const DOTA_DAMAGE_FLAG_NON_LETHAL: i32 = 128;
    pub const DOTA_DAMAGE_FLAG_NO_DAMAGE_MULTIPLIERS: i32 = 512;
    pub const DOTA_DAMAGE_FLAG_NO_DIRECTOR_EVENT: i32 = 64;
    pub const DOTA_DAMAGE_FLAG_NO_REFLECTION: i32 = 1048576;
    pub const DOTA_DAMAGE_FLAG_NO_SPELL_AMPLIFICATION: i32 = 1024;
    pub const DOTA_DAMAGE_FLAG_NO_SPELL_LIFESTEAL: i32 = 4096;
    pub const DOTA_DAMAGE_FLAG_PROPERTY_FIRE: i32 = 8192;
    pub const DOTA_DAMAGE_FLAG_REFLECTION: i32 = 16;
    pub const DOTA_DAMAGE_FLAG_SECONDARY_PROJECTILE_ATTACK: i32 = 32768;
    pub const DOTA_HUD_CUSTOMUI_BEHIND_HUD_ELEMENTS: i32 = 30;
    pub const DOTA_HUD_VISIBILITY_ACTION_MINIMAP: i32 = 4;
    pub const DOTA_HUD_VISIBILITY_ACTION_PANEL: i32 = 3;
    pub const DOTA_HUD_VISIBILITY_AGHANIMS_STATUS: i32 = 31;
    pub const DOTA_HUD_VISIBILITY_COUNT: i32 = 37;
    pub const DOTA_HUD_VISIBILITY_ENDGAME: i32 = 23;
    pub const DOTA_HUD_VISIBILITY_ENDGAME_CHAT: i32 = 24;
    pub const DOTA_HUD_VISIBILITY_FIGHT_RECAP: i32 = 28;
    pub const DOTA_HUD_VISIBILITY_HERO_SELECTION_CLOCK: i32 = 16;
    pub const DOTA_HUD_VISIBILITY_HERO_SELECTION_GAME_NAME: i32 = 15;
    pub const DOTA_HUD_VISIBILITY_HERO_SELECTION_HEADER: i32 = 17;
    pub const DOTA_HUD_VISIBILITY_HERO_SELECTION_TEAMS: i32 = 14;
    pub const DOTA_HUD_VISIBILITY_INVALID: i32 = -1;
    pub const DOTA_HUD_VISIBILITY_INVENTORY_COURIER: i32 = 9;
    pub const DOTA_HUD_VISIBILITY_INVENTORY_GOLD: i32 = 11;
    pub const DOTA_HUD_VISIBILITY_INVENTORY_ITEMS: i32 = 7;
    pub const DOTA_HUD_VISIBILITY_INVENTORY_NEUTRAL_CRAFT: i32 = 33;
    pub const DOTA_HUD_VISIBILITY_INVENTORY_NEUTRAL_SLOT: i32 = 34;
    pub const DOTA_HUD_VISIBILITY_INVENTORY_PANEL: i32 = 5;
    pub const DOTA_HUD_VISIBILITY_INVENTORY_PROTECT: i32 = 10;
    pub const DOTA_HUD_VISIBILITY_INVENTORY_QUICKBUY: i32 = 8;
    pub const DOTA_HUD_VISIBILITY_INVENTORY_SHOP: i32 = 6;
    pub const DOTA_HUD_VISIBILITY_INVENTORY_TPSCROLL: i32 = 35;
    pub const DOTA_HUD_VISIBILITY_KILLCAM: i32 = 27;
    pub const DOTA_HUD_VISIBILITY_PREGAME_HERO_SELECTION: i32 = 32;
    pub const DOTA_HUD_VISIBILITY_PREGAME_STRATEGYUI: i32 = 26;
    pub const DOTA_HUD_VISIBILITY_QUICK_STATS: i32 = 25;
    pub const DOTA_HUD_VISIBILITY_SHOP_COMMONITEMS: i32 = 13;
    pub const DOTA_HUD_VISIBILITY_SHOP_SUGGESTEDITEMS: i32 = 12;
    pub const DOTA_HUD_VISIBILITY_TALENTS: i32 = 36;
    pub const DOTA_HUD_VISIBILITY_TOP_BAR: i32 = 29;
    pub const DOTA_HUD_VISIBILITY_TOP_BAR_BACKGROUND: i32 = 19;
    pub const DOTA_HUD_VISIBILITY_TOP_BAR_DIRE_TEAM: i32 = 21;
    pub const DOTA_HUD_VISIBILITY_TOP_BAR_RADIANT_TEAM: i32 = 20;
    pub const DOTA_HUD_VISIBILITY_TOP_BAR_SCORE: i32 = 22;
    pub const DOTA_HUD_VISIBILITY_TOP_HEROES: i32 = 1;
    pub const DOTA_HUD_VISIBILITY_TOP_MENU_BUTTONS: i32 = 18;
    pub const DOTA_HUD_VISIBILITY_TOP_SCOREBOARD: i32 = 2;
    pub const DOTA_HUD_VISIBILITY_TOP_TIMEOFDAY: i32 = 0;
    pub const DOTA_INVENTORY_ALLOW_DROP_AT_FOUNTAIN: i32 = 8;
    pub const DOTA_INVENTORY_ALLOW_DROP_ON_GROUND: i32 = 4;
    pub const DOTA_INVENTORY_ALLOW_MAIN: i32 = 1;
    pub const DOTA_INVENTORY_ALLOW_NONE: i32 = 0;
    pub const DOTA_INVENTORY_ALLOW_STASH: i32 = 2;
    pub const DOTA_INVENTORY_ALL_ACCESS: i32 = 3;
    pub const DOTA_INVENTORY_LIMIT_DROP_ON_GROUND: i32 = 16;
    pub const DOTA_DEFAULT_MAX_TEAM: i32 = 5;
    pub const DOTA_DEFAULT_MAX_TEAM_PLAYERS: i32 = 10;
    pub const DOTA_MAX_PLAYERS: i32 = 64;
    pub const DOTA_MAX_PLAYER_TEAMS: i32 = 10;
    pub const DOTA_MAX_SPECTATOR_LOBBY_SIZE: i32 = 15;
    pub const DOTA_MAX_SPECTATOR_TEAM_SIZE: i32 = 40;
    pub const DOTA_MAX_TEAM: i32 = 24;
    pub const DOTA_MAX_TEAM_PLAYERS: i32 = 24;
    pub const DOTA_MINIMAP_EVENT_ANCIENT_UNDER_ATTACK: i32 = 2;
    pub const DOTA_MINIMAP_EVENT_BASE_GLYPHED: i32 = 8;
    pub const DOTA_MINIMAP_EVENT_BASE_UNDER_ATTACK: i32 = 4;
    pub const DOTA_MINIMAP_EVENT_CANCEL_TELEPORTING: i32 = 2048;
    pub const DOTA_MINIMAP_EVENT_ENEMY_TELEPORTING: i32 = 1024;
    pub const DOTA_MINIMAP_EVENT_HINT_LOCATION: i32 = 512;
    pub const DOTA_MINIMAP_EVENT_MOVE_TO_TARGET: i32 = 16384;
    pub const DOTA_MINIMAP_EVENT_RADAR: i32 = 4096;
    pub const DOTA_MINIMAP_EVENT_RADAR_TARGET: i32 = 8192;
    pub const DOTA_MINIMAP_EVENT_TEAMMATE_DIED: i32 = 64;
    pub const DOTA_MINIMAP_EVENT_TEAMMATE_TELEPORTING: i32 = 32;
    pub const DOTA_MINIMAP_EVENT_TEAMMATE_UNDER_ATTACK: i32 = 16;
    pub const DOTA_MINIMAP_EVENT_TUTORIAL_TASK_ACTIVE: i32 = 128;
    pub const DOTA_MINIMAP_EVENT_TUTORIAL_TASK_FINISHED: i32 = 256;
    pub const MODIFIER_ATTRIBUTE_AURA_PRIORITY: i32 = 8;
    pub const MODIFIER_ATTRIBUTE_DUPLICATED: i32 = 32;
    pub const MODIFIER_ATTRIBUTE_IGNORE_DODGE: i32 = 16;
    pub const MODIFIER_ATTRIBUTE_IGNORE_INVULNERABLE: i32 = 4;
    pub const MODIFIER_ATTRIBUTE_MULTIPLE: i32 = 2;
    pub const MODIFIER_ATTRIBUTE_NONE: i32 = 0;
    pub const MODIFIER_ATTRIBUTE_PERMANENT: i32 = 1;
    pub const DOTA_MUSIC_STATUS_BATTLE: i32 = 2;
    pub const DOTA_MUSIC_STATUS_DEAD: i32 = 4;
    pub const DOTA_MUSIC_STATUS_EXPLORATION: i32 = 1;
    pub const DOTA_MUSIC_STATUS_LAST: i32 = 5;
    pub const DOTA_MUSIC_STATUS_NONE: i32 = 0;
    pub const DOTA_MUSIC_STATUS_PRE_GAME_EXPLORATION: i32 = 3;
    pub const DOTA_POST_GAME_COLUMN_ASSISTS: i32 = 4;
    pub const DOTA_POST_GAME_COLUMN_DAMAGE: i32 = 8;
    pub const DOTA_POST_GAME_COLUMN_DEATHS: i32 = 3;
    pub const DOTA_POST_GAME_COLUMN_DENIES: i32 = 7;
    pub const DOTA_POST_GAME_COLUMN_HEALING: i32 = 9;
    pub const DOTA_POST_GAME_COLUMN_ITEMS: i32 = 1;
    pub const DOTA_POST_GAME_COLUMN_KILLS: i32 = 2;
    pub const DOTA_POST_GAME_COLUMN_LAST_HITS: i32 = 6;
    pub const DOTA_POST_GAME_COLUMN_LEVEL: i32 = 0;
    pub const DOTA_POST_GAME_COLUMN_MAX: i32 = 10;
    pub const DOTA_POST_GAME_COLUMN_NET_WORTH: i32 = 5;
    pub const DOTA_POST_GAME_LAYOUT_DOUBLE_COLUMN: i32 = 0;
    pub const DOTA_POST_GAME_LAYOUT_MAX: i32 = 2;
    pub const DOTA_POST_GAME_LAYOUT_SINGLE_COLUMN: i32 = 1;
    pub const DOTA_PROJECTILE_ATTACHMENT_ATTACK_1: i32 = 1;
    pub const DOTA_PROJECTILE_ATTACHMENT_ATTACK_2: i32 = 2;
    pub const DOTA_PROJECTILE_ATTACHMENT_ATTACK_3: i32 = 4;
    pub const DOTA_PROJECTILE_ATTACHMENT_ATTACK_4: i32 = 5;
    pub const DOTA_PROJECTILE_ATTACHMENT_HITLOCATION: i32 = 3;
    pub const DOTA_PROJECTILE_ATTACHMENT_LAST: i32 = 7;
    pub const DOTA_PROJECTILE_ATTACHMENT_NONE: i32 = 0;
    pub const DOTA_PROJECTILE_ATTACHMENT_WEAPON: i32 = 6;
    pub const DOTA_ITEM_SLOT_1: i32 = 0;
    pub const DOTA_ITEM_SLOT_2: i32 = 1;
    pub const DOTA_ITEM_SLOT_3: i32 = 2;
    pub const DOTA_ITEM_SLOT_4: i32 = 3;
    pub const DOTA_ITEM_SLOT_5: i32 = 4;
    pub const DOTA_ITEM_SLOT_6: i32 = 5;
    pub const DOTA_ITEM_SLOT_7: i32 = 6;
    pub const DOTA_ITEM_SLOT_8: i32 = 7;
    pub const DOTA_ITEM_SLOT_9: i32 = 8;
    pub const DOTA_STASH_SLOT_1: i32 = 9;
    pub const DOTA_STASH_SLOT_2: i32 = 10;
    pub const DOTA_STASH_SLOT_3: i32 = 11;
    pub const DOTA_STASH_SLOT_4: i32 = 12;
    pub const DOTA_STASH_SLOT_5: i32 = 13;
    pub const DOTA_STASH_SLOT_6: i32 = 14;
    pub const DOTA_LOADOUT_PERSONA_1_END: i32 = 77;
    pub const DOTA_LOADOUT_PERSONA_1_START: i32 = 40;
    pub const DOTA_LOADOUT_PERSONA_2_END: i32 = 115;
    pub const DOTA_LOADOUT_PERSONA_2_START: i32 = 78;
    pub const DOTA_LOADOUT_TYPE_ABILITY1: i32 = 25;
    pub const DOTA_LOADOUT_TYPE_ABILITY1_PERSONA_1: i32 = 63;
    pub const DOTA_LOADOUT_TYPE_ABILITY1_PERSONA_2: i32 = 101;
    pub const DOTA_LOADOUT_TYPE_ABILITY2: i32 = 26;
    pub const DOTA_LOADOUT_TYPE_ABILITY2_PERSONA_1: i32 = 64;
    pub const DOTA_LOADOUT_TYPE_ABILITY2_PERSONA_2: i32 = 102;
    pub const DOTA_LOADOUT_TYPE_ABILITY3: i32 = 27;
    pub const DOTA_LOADOUT_TYPE_ABILITY3_PERSONA_1: i32 = 65;
    pub const DOTA_LOADOUT_TYPE_ABILITY3_PERSONA_2: i32 = 103;
    pub const DOTA_LOADOUT_TYPE_ABILITY4: i32 = 28;
    pub const DOTA_LOADOUT_TYPE_ABILITY4_PERSONA_1: i32 = 66;
    pub const DOTA_LOADOUT_TYPE_ABILITY4_PERSONA_2: i32 = 104;
    pub const DOTA_LOADOUT_TYPE_ABILITY_ATTACK: i32 = 24;
    pub const DOTA_LOADOUT_TYPE_ABILITY_ATTACK_PERSONA_1: i32 = 62;
    pub const DOTA_LOADOUT_TYPE_ABILITY_ATTACK_PERSONA_2: i32 = 100;
    pub const DOTA_LOADOUT_TYPE_ABILITY_EFFECTS_1: i32 = 30;
    pub const DOTA_LOADOUT_TYPE_ABILITY_EFFECTS_1_PERSONA_1: i32 = 68;
    pub const DOTA_LOADOUT_TYPE_ABILITY_EFFECTS_1_PERSONA_2: i32 = 106;
    pub const DOTA_LOADOUT_TYPE_ABILITY_EFFECTS_2: i32 = 31;
    pub const DOTA_LOADOUT_TYPE_ABILITY_EFFECTS_2_PERSONA_1: i32 = 69;
    pub const DOTA_LOADOUT_TYPE_ABILITY_EFFECTS_2_PERSONA_2: i32 = 107;
    pub const DOTA_LOADOUT_TYPE_ABILITY_EFFECTS_3: i32 = 32;
    pub const DOTA_LOADOUT_TYPE_ABILITY_EFFECTS_3_PERSONA_1: i32 = 70;
    pub const DOTA_LOADOUT_TYPE_ABILITY_EFFECTS_3_PERSONA_2: i32 = 108;
    pub const DOTA_LOADOUT_TYPE_ABILITY_EFFECTS_4: i32 = 33;
    pub const DOTA_LOADOUT_TYPE_ABILITY_EFFECTS_4_PERSONA_1: i32 = 71;
    pub const DOTA_LOADOUT_TYPE_ABILITY_EFFECTS_4_PERSONA_2: i32 = 109;
    pub const DOTA_LOADOUT_TYPE_ABILITY_EFFECTS_5: i32 = 34;
    pub const DOTA_LOADOUT_TYPE_ABILITY_EFFECTS_5_PERSONA_1: i32 = 72;
    pub const DOTA_LOADOUT_TYPE_ABILITY_EFFECTS_5_PERSONA_2: i32 = 110;
    pub const DOTA_LOADOUT_TYPE_ABILITY_EFFECTS_6: i32 = 35;
    pub const DOTA_LOADOUT_TYPE_ABILITY_EFFECTS_6_PERSONA_1: i32 = 73;
    pub const DOTA_LOADOUT_TYPE_ABILITY_EFFECTS_6_PERSONA_2: i32 = 111;
    pub const DOTA_LOADOUT_TYPE_ABILITY_EFFECTS_7: i32 = 36;
    pub const DOTA_LOADOUT_TYPE_ABILITY_EFFECTS_7_PERSONA_1: i32 = 74;
    pub const DOTA_LOADOUT_TYPE_ABILITY_EFFECTS_7_PERSONA_2: i32 = 112;
    pub const DOTA_LOADOUT_TYPE_ABILITY_EFFECTS_8: i32 = 37;
    pub const DOTA_LOADOUT_TYPE_ABILITY_EFFECTS_8_PERSONA_1: i32 = 75;
    pub const DOTA_LOADOUT_TYPE_ABILITY_EFFECTS_8_PERSONA_2: i32 = 113;
    pub const DOTA_LOADOUT_TYPE_ABILITY_EFFECTS_9: i32 = 38;
    pub const DOTA_LOADOUT_TYPE_ABILITY_EFFECTS_9_PERSONA_1: i32 = 76;
    pub const DOTA_LOADOUT_TYPE_ABILITY_EFFECTS_9_PERSONA_2: i32 = 114;
    pub const DOTA_LOADOUT_TYPE_ABILITY_ULTIMATE: i32 = 29;
    pub const DOTA_LOADOUT_TYPE_ABILITY_ULTIMATE_PERSONA_1: i32 = 67;
    pub const DOTA_LOADOUT_TYPE_ABILITY_ULTIMATE_PERSONA_2: i32 = 105;
    pub const DOTA_LOADOUT_TYPE_AMBIENT_EFFECTS: i32 = 23;
    pub const DOTA_LOADOUT_TYPE_AMBIENT_EFFECTS_PERSONA_1: i32 = 61;
    pub const DOTA_LOADOUT_TYPE_AMBIENT_EFFECTS_PERSONA_2: i32 = 99;
    pub const DOTA_LOADOUT_TYPE_ANCIENT: i32 = 147;
    pub const DOTA_LOADOUT_TYPE_ANNOUNCER: i32 = 118;
    pub const DOTA_LOADOUT_TYPE_ARMOR: i32 = 7;
    pub const DOTA_LOADOUT_TYPE_ARMOR_PERSONA_1: i32 = 47;
    pub const DOTA_LOADOUT_TYPE_ARMOR_PERSONA_2: i32 = 85;
    pub const DOTA_LOADOUT_TYPE_ARMS: i32 = 6;
    pub const DOTA_LOADOUT_TYPE_ARMS_PERSONA_1: i32 = 46;
    pub const DOTA_LOADOUT_TYPE_ARMS_PERSONA_2: i32 = 84;
    pub const DOTA_LOADOUT_TYPE_BACK: i32 = 10;
    pub const DOTA_LOADOUT_TYPE_BACK_PERSONA_1: i32 = 50;
    pub const DOTA_LOADOUT_TYPE_BACK_PERSONA_2: i32 = 88;
    pub const DOTA_LOADOUT_TYPE_BELT: i32 = 8;
    pub const DOTA_LOADOUT_TYPE_BELT_PERSONA_1: i32 = 48;
    pub const DOTA_LOADOUT_TYPE_BELT_PERSONA_2: i32 = 86;
    pub const DOTA_LOADOUT_TYPE_BLINK_EFFECT: i32 = 129;
    pub const DOTA_LOADOUT_TYPE_BODY_HEAD: i32 = 17;
    pub const DOTA_LOADOUT_TYPE_BODY_HEAD_PERSONA_1: i32 = 55;
    pub const DOTA_LOADOUT_TYPE_BODY_HEAD_PERSONA_2: i32 = 93;
    pub const DOTA_LOADOUT_TYPE_COSTUME: i32 = 15;
    pub const DOTA_LOADOUT_TYPE_COUNT: i32 = 150;
    pub const DOTA_LOADOUT_TYPE_COURIER: i32 = 117;
    pub const DOTA_LOADOUT_TYPE_COURIER_EFFECT: i32 = 142;
    pub const DOTA_LOADOUT_TYPE_CURSOR_PACK: i32 = 127;
    pub const DOTA_LOADOUT_TYPE_DEATH_EFFECT: i32 = 139;
    pub const DOTA_LOADOUT_TYPE_DIRE_CREEPS: i32 = 133;
    pub const DOTA_LOADOUT_TYPE_DIRE_SIEGE_CREEPS: i32 = 144;
    pub const DOTA_LOADOUT_TYPE_DIRE_TOWER: i32 = 135;
    pub const DOTA_LOADOUT_TYPE_EMBLEM: i32 = 130;
    pub const DOTA_LOADOUT_TYPE_GLOVES: i32 = 11;
    pub const DOTA_LOADOUT_TYPE_GLOVES_PERSONA_1: i32 = 52;
    pub const DOTA_LOADOUT_TYPE_GLOVES_PERSONA_2: i32 = 90;
    pub const DOTA_LOADOUT_TYPE_HEAD: i32 = 4;
    pub const DOTA_LOADOUT_TYPE_HEAD_EFFECT: i32 = 140;
    pub const DOTA_LOADOUT_TYPE_HEAD_PERSONA_1: i32 = 44;
    pub const DOTA_LOADOUT_TYPE_HEAD_PERSONA_2: i32 = 82;
    pub const DOTA_LOADOUT_TYPE_HEROIC_STATUE: i32 = 125;
    pub const DOTA_LOADOUT_TYPE_HERO_BASE: i32 = 16;
    pub const DOTA_LOADOUT_TYPE_HERO_EFFIGY: i32 = 22;
    pub const DOTA_LOADOUT_TYPE_HERO_EFFIGY_PERSONA_1: i32 = 60;
    pub const DOTA_LOADOUT_TYPE_HERO_EFFIGY_PERSONA_2: i32 = 98;
    pub const DOTA_LOADOUT_TYPE_HUD_SKIN: i32 = 122;
    pub const DOTA_LOADOUT_TYPE_INVALID: i32 = -1;
    pub const DOTA_LOADOUT_TYPE_KILL_EFFECT: i32 = 138;
    pub const DOTA_LOADOUT_TYPE_LEGS: i32 = 12;
    pub const DOTA_LOADOUT_TYPE_LEGS_PERSONA_1: i32 = 51;
    pub const DOTA_LOADOUT_TYPE_LEGS_PERSONA_2: i32 = 89;
    pub const DOTA_LOADOUT_TYPE_LOADING_SCREEN: i32 = 123;
    pub const DOTA_LOADOUT_TYPE_MAP_EFFECT: i32 = 141;
    pub const DOTA_LOADOUT_TYPE_MEGA_KILLS: i32 = 119;
    pub const DOTA_LOADOUT_TYPE_MISC: i32 = 14;
    pub const DOTA_LOADOUT_TYPE_MISC_PERSONA_1: i32 = 54;
    pub const DOTA_LOADOUT_TYPE_MISC_PERSONA_2: i32 = 92;
    pub const DOTA_LOADOUT_TYPE_MOUNT: i32 = 18;
    pub const DOTA_LOADOUT_TYPE_MOUNT_PERSONA_1: i32 = 56;
    pub const DOTA_LOADOUT_TYPE_MOUNT_PERSONA_2: i32 = 94;
    pub const DOTA_LOADOUT_TYPE_MULTIKILL_BANNER: i32 = 126;
    pub const DOTA_LOADOUT_TYPE_MUSIC: i32 = 120;
    pub const DOTA_LOADOUT_TYPE_NECK: i32 = 9;
    pub const DOTA_LOADOUT_TYPE_NECK_PERSONA_1: i32 = 49;
    pub const DOTA_LOADOUT_TYPE_NECK_PERSONA_2: i32 = 87;
    pub const DOTA_LOADOUT_TYPE_NONE: i32 = 149;
    pub const DOTA_LOADOUT_TYPE_OFFHAND_WEAPON: i32 = 1;
    pub const DOTA_LOADOUT_TYPE_OFFHAND_WEAPON2: i32 = 3;
    pub const DOTA_LOADOUT_TYPE_OFFHAND_WEAPON2_PERSONA_1: i32 = 43;
    pub const DOTA_LOADOUT_TYPE_OFFHAND_WEAPON2_PERSONA_2: i32 = 81;
    pub const DOTA_LOADOUT_TYPE_OFFHAND_WEAPON_PERSONA_1: i32 = 41;
    pub const DOTA_LOADOUT_TYPE_OFFHAND_WEAPON_PERSONA_2: i32 = 79;
    pub const DOTA_LOADOUT_TYPE_PERSONA_SELECTOR: i32 = 116;
    pub const DOTA_LOADOUT_TYPE_PET_EFFIGY: i32 = 148;
    pub const DOTA_LOADOUT_TYPE_RADIANT_CREEPS: i32 = 132;
    pub const DOTA_LOADOUT_TYPE_RADIANT_SIEGE_CREEPS: i32 = 143;
    pub const DOTA_LOADOUT_TYPE_RADIANT_TOWER: i32 = 134;
    pub const DOTA_LOADOUT_TYPE_ROSHAN: i32 = 145;
    pub const DOTA_LOADOUT_TYPE_SHAPESHIFT: i32 = 20;
    pub const DOTA_LOADOUT_TYPE_SHAPESHIFT_PERSONA_1: i32 = 58;
    pub const DOTA_LOADOUT_TYPE_SHAPESHIFT_PERSONA_2: i32 = 96;
    pub const DOTA_LOADOUT_TYPE_SHOULDER: i32 = 5;
    pub const DOTA_LOADOUT_TYPE_SHOULDER_PERSONA_1: i32 = 45;
    pub const DOTA_LOADOUT_TYPE_SHOULDER_PERSONA_2: i32 = 83;
    pub const DOTA_LOADOUT_TYPE_STREAK_EFFECT: i32 = 137;
    pub const DOTA_LOADOUT_TYPE_SUMMON: i32 = 19;
    pub const DOTA_LOADOUT_TYPE_SUMMON_PERSONA_1: i32 = 57;
    pub const DOTA_LOADOUT_TYPE_SUMMON_PERSONA_2: i32 = 95;
    pub const DOTA_LOADOUT_TYPE_TAIL: i32 = 13;
    pub const DOTA_LOADOUT_TYPE_TAIL_PERSONA_1: i32 = 53;
    pub const DOTA_LOADOUT_TYPE_TAIL_PERSONA_2: i32 = 91;
    pub const DOTA_LOADOUT_TYPE_TAUNT: i32 = 21;
    pub const DOTA_LOADOUT_TYPE_TAUNT_PERSONA_1: i32 = 59;
    pub const DOTA_LOADOUT_TYPE_TAUNT_PERSONA_2: i32 = 97;
    pub const DOTA_LOADOUT_TYPE_TELEPORT_EFFECT: i32 = 128;
    pub const DOTA_LOADOUT_TYPE_TERRAIN: i32 = 131;
    pub const DOTA_LOADOUT_TYPE_TORMENTOR: i32 = 146;
    pub const DOTA_LOADOUT_TYPE_VERSUS_SCREEN: i32 = 136;
    pub const DOTA_LOADOUT_TYPE_VOICE: i32 = 39;
    pub const DOTA_LOADOUT_TYPE_VOICE_PERSONA_1: i32 = 77;
    pub const DOTA_LOADOUT_TYPE_VOICE_PERSONA_2: i32 = 115;
    pub const DOTA_LOADOUT_TYPE_WARD: i32 = 121;
    pub const DOTA_LOADOUT_TYPE_WEAPON: i32 = 0;
    pub const DOTA_LOADOUT_TYPE_WEAPON2: i32 = 2;
    pub const DOTA_LOADOUT_TYPE_WEAPON2_PERSONA_1: i32 = 42;
    pub const DOTA_LOADOUT_TYPE_WEAPON2_PERSONA_2: i32 = 80;
    pub const DOTA_LOADOUT_TYPE_WEAPON_PERSONA_1: i32 = 40;
    pub const DOTA_LOADOUT_TYPE_WEAPON_PERSONA_2: i32 = 78;
    pub const DOTA_LOADOUT_TYPE_WEATHER: i32 = 124;
    pub const DOTA_PLAYER_LOADOUT_END: i32 = 148;
    pub const DOTA_PLAYER_LOADOUT_START: i32 = 117;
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
    pub const DOTA_UNIT_ATTACK_CAPABILITY_BIT_COUNT: i32 = 3;
    pub const DOTA_UNIT_CAP_MELEE_ATTACK: i32 = 1;
    pub const DOTA_UNIT_CAP_NO_ATTACK: i32 = 0;
    pub const DOTA_UNIT_CAP_RANGED_ATTACK: i32 = 2;
    pub const DOTA_UNIT_CAP_RANGED_ATTACK_DIRECTIONAL: i32 = 4;
    pub const DOTA_UNIT_CAP_MOVE_FLY: i32 = 2;
    pub const DOTA_UNIT_CAP_MOVE_GROUND: i32 = 1;
    pub const DOTA_UNIT_CAP_MOVE_NONE: i32 = 0;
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
    pub const DOTA_GAMERULES_STATE_CUSTOM_GAME_SETUP: i32 = 2;
    pub const DOTA_GAMERULES_STATE_DISCONNECT: i32 = 12;
    pub const DOTA_GAMERULES_STATE_GAME_IN_PROGRESS: i32 = 10;
    pub const DOTA_GAMERULES_STATE_HERO_SELECTION: i32 = 4;
    pub const DOTA_GAMERULES_STATE_INIT: i32 = 0;
    pub const DOTA_GAMERULES_STATE_PLAYER_DRAFT: i32 = 3;
    pub const DOTA_GAMERULES_STATE_POST_GAME: i32 = 11;
    pub const DOTA_GAMERULES_STATE_PRE_GAME: i32 = 8;
    pub const DOTA_GAMERULES_STATE_SCENARIO_SETUP: i32 = 9;
    pub const DOTA_GAMERULES_STATE_STRATEGY_TIME: i32 = 5;
    pub const DOTA_GAMERULES_STATE_TEAM_SHOWCASE: i32 = 6;
    pub const DOTA_GAMERULES_STATE_WAIT_FOR_MAP_TO_LOAD: i32 = 7;
    pub const DOTA_GAMERULES_STATE_WAIT_FOR_PLAYERS_TO_LOAD: i32 = 1;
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
    pub const DOTA_DAMAGE_CATEGORY_ATTACK: i32 = 1;
    pub const DOTA_DAMAGE_CATEGORY_BARRIER: i32 = 2;
    pub const DOTA_DAMAGE_CATEGORY_SPELL: i32 = 0;
    pub const DOTA_DEFAULT_UI_ACTION_MINIMAP: i32 = 4;
    pub const DOTA_DEFAULT_UI_ACTION_PANEL: i32 = 3;
    pub const DOTA_DEFAULT_UI_AGHANIMS_STATUS: i32 = 31;
    pub const DOTA_DEFAULT_UI_CUSTOMUI_BEHIND_HUD_ELEMENTS: i32 = 30;
    pub const DOTA_DEFAULT_UI_ELEMENT_COUNT: i32 = 37;
    pub const DOTA_DEFAULT_UI_ENDGAME: i32 = 23;
    pub const DOTA_DEFAULT_UI_ENDGAME_CHAT: i32 = 24;
    pub const DOTA_DEFAULT_UI_FIGHT_RECAP: i32 = 28;
    pub const DOTA_DEFAULT_UI_FLYOUT_SCOREBOARD: i32 = 2;
    pub const DOTA_DEFAULT_UI_HERO_SELECTION_CLOCK: i32 = 16;
    pub const DOTA_DEFAULT_UI_HERO_SELECTION_GAME_NAME: i32 = 15;
    pub const DOTA_DEFAULT_UI_HERO_SELECTION_HEADER: i32 = 17;
    pub const DOTA_DEFAULT_UI_HERO_SELECTION_TEAMS: i32 = 14;
    pub const DOTA_DEFAULT_UI_INVALID: i32 = -1;
    pub const DOTA_DEFAULT_UI_INVENTORY_COURIER: i32 = 9;
    pub const DOTA_DEFAULT_UI_INVENTORY_GOLD: i32 = 11;
    pub const DOTA_DEFAULT_UI_INVENTORY_ITEMS: i32 = 7;
    pub const DOTA_DEFAULT_UI_INVENTORY_NEUTRAL_CRAFT: i32 = 33;
    pub const DOTA_DEFAULT_UI_INVENTORY_NEUTRAL_SLOT: i32 = 34;
    pub const DOTA_DEFAULT_UI_INVENTORY_PANEL: i32 = 5;
    pub const DOTA_DEFAULT_UI_INVENTORY_PROTECT: i32 = 10;
    pub const DOTA_DEFAULT_UI_INVENTORY_QUICKBUY: i32 = 8;
    pub const DOTA_DEFAULT_UI_INVENTORY_SHOP: i32 = 6;
    pub const DOTA_DEFAULT_UI_INVENTORY_TPSCROLL: i32 = 35;
    pub const DOTA_DEFAULT_UI_KILLCAM: i32 = 27;
    pub const DOTA_DEFAULT_UI_PREGAME_HERO_SELECTION: i32 = 32;
    pub const DOTA_DEFAULT_UI_PREGAME_STRATEGYUI: i32 = 26;
    pub const DOTA_DEFAULT_UI_QUICK_STATS: i32 = 25;
    pub const DOTA_DEFAULT_UI_SHOP_COMMONITEMS: i32 = 13;
    pub const DOTA_DEFAULT_UI_SHOP_SUGGESTEDITEMS: i32 = 12;
    pub const DOTA_DEFAULT_UI_TALENTS: i32 = 36;
    pub const DOTA_DEFAULT_UI_TOP_BAR: i32 = 29;
    pub const DOTA_DEFAULT_UI_TOP_BAR_BACKGROUND: i32 = 19;
    pub const DOTA_DEFAULT_UI_TOP_BAR_DIRE_TEAM: i32 = 21;
    pub const DOTA_DEFAULT_UI_TOP_BAR_RADIANT_TEAM: i32 = 20;
    pub const DOTA_DEFAULT_UI_TOP_BAR_SCORE: i32 = 22;
    pub const DOTA_DEFAULT_UI_TOP_HEROES: i32 = 1;
    pub const DOTA_DEFAULT_UI_TOP_MENU_BUTTONS: i32 = 18;
    pub const DOTA_DEFAULT_UI_TOP_TIMEOFDAY: i32 = 0;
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
    pub const DOTA_ModifyGold_AbandonedRedistribute: i32 = 5;
    pub const DOTA_ModifyGold_AbilityCost: i32 = 7;
    pub const DOTA_ModifyGold_AbilityGold: i32 = 19;
    pub const DOTA_ModifyGold_BountyRune: i32 = 17;
    pub const DOTA_ModifyGold_Building: i32 = 11;
    pub const DOTA_ModifyGold_Buyback: i32 = 2;
    pub const DOTA_ModifyGold_CheatCommand: i32 = 8;
    pub const DOTA_ModifyGold_CourierKill: i32 = 16;
    pub const DOTA_ModifyGold_CourierKilledByThisPlayer: i32 = 21;
    pub const DOTA_ModifyGold_CreepKill: i32 = 13;
    pub const DOTA_ModifyGold_Death: i32 = 1;
    pub const DOTA_ModifyGold_GameTick: i32 = 10;
    pub const DOTA_ModifyGold_HeroKill: i32 = 12;
    pub const DOTA_ModifyGold_Midas: i32 = 23;
    pub const DOTA_ModifyGold_NeutralKill: i32 = 14;
    pub const DOTA_ModifyGold_PurchaseConsumable: i32 = 3;
    pub const DOTA_ModifyGold_PurchaseItem: i32 = 4;
    pub const DOTA_ModifyGold_RoshanKill: i32 = 15;
    pub const DOTA_ModifyGold_SelectionPenalty: i32 = 9;
    pub const DOTA_ModifyGold_SellItem: i32 = 6;
    pub const DOTA_ModifyGold_SharedGold: i32 = 18;
    pub const DOTA_ModifyGold_SummonKill: i32 = 22;
    pub const DOTA_ModifyGold_Unspecified: i32 = 0;
    pub const DOTA_ModifyGold_WardKill: i32 = 20;
    pub const DOTA_ModifyXP_CatchUp: i32 = 6;
    pub const DOTA_ModifyXP_CreepKill: i32 = 2;
    pub const DOTA_ModifyXP_HeroAbility: i32 = 7;
    pub const DOTA_ModifyXP_HeroKill: i32 = 1;
    pub const DOTA_ModifyXP_MAX: i32 = 9;
    pub const DOTA_ModifyXP_Outpost: i32 = 5;
    pub const DOTA_ModifyXP_RoshanKill: i32 = 3;
    pub const DOTA_ModifyXP_SummonKill: i32 = 8;
    pub const DOTA_ModifyXP_TomeOfKnowledge: i32 = 4;
    pub const DOTA_ModifyXP_Unspecified: i32 = 0;
    pub const ITEM_FULLY_SHAREABLE: i32 = 0;
    pub const ITEM_NOT_SHAREABLE: i32 = 2;
    pub const ITEM_PARTIALLY_SHAREABLE: i32 = 1;
    pub const ACT_DOTA_ALCHEMIST_CHEMICAL_RAGE_END: i32 = 1580;
    pub const ACT_DOTA_ALCHEMIST_CHEMICAL_RAGE_START: i32 = 1572;
    pub const ACT_DOTA_ALCHEMIST_CONCOCTION: i32 = 1573;
    pub const ACT_DOTA_ALCHEMIST_CONCOCTION_THROW: i32 = 1579;
    pub const ACT_DOTA_AMBUSH: i32 = 1627;
    pub const ACT_DOTA_ANCESTRAL_SPIRIT: i32 = 1677;
    pub const ACT_DOTA_ARCTIC_BURN_END: i32 = 1682;
    pub const ACT_DOTA_AREA_DENY: i32 = 1661;
    pub const ACT_DOTA_ATTACK: i32 = 1503;
    pub const ACT_DOTA_ATTACK2: i32 = 1504;
    pub const ACT_DOTA_ATTACK_EVENT: i32 = 1505;
    pub const ACT_DOTA_ATTACK_EVENT_BASH: i32 = 1705;
    pub const ACT_DOTA_ATTACK_SPECIAL: i32 = 1758;
    pub const ACT_DOTA_AW_MAGNETIC_FIELD: i32 = 1707;
    pub const ACT_DOTA_BELLYACHE_END: i32 = 1614;
    pub const ACT_DOTA_BELLYACHE_LOOP: i32 = 1613;
    pub const ACT_DOTA_BELLYACHE_START: i32 = 1612;
    pub const ACT_DOTA_BLINK_DAGGER: i32 = 1732;
    pub const ACT_DOTA_BLINK_DAGGER_END: i32 = 1733;
    pub const ACT_DOTA_BRIDGE_DESTROY: i32 = 1640;
    pub const ACT_DOTA_BRIDGE_THREAT: i32 = 1650;
    pub const ACT_DOTA_CAGED_CREEP_RAGE: i32 = 1644;
    pub const ACT_DOTA_CAGED_CREEP_RAGE_OUT: i32 = 1645;
    pub const ACT_DOTA_CAGED_CREEP_SMASH: i32 = 1646;
    pub const ACT_DOTA_CAGED_CREEP_SMASH_OUT: i32 = 1647;
    pub const ACT_DOTA_CANCEL_SIREN_SONG: i32 = 1599;
    pub const ACT_DOTA_CAPTURE: i32 = 1533;
    pub const ACT_DOTA_CAPTURE_CARD: i32 = 1717;
    pub const ACT_DOTA_CAPTURE_PET: i32 = 1698;
    pub const ACT_DOTA_CAPTURE_RARE: i32 = 1706;
    pub const ACT_DOTA_CAST_ABILITY_1: i32 = 1510;
    pub const ACT_DOTA_CAST_ABILITY_1_END: i32 = 1540;
    pub const ACT_DOTA_CAST_ABILITY_2: i32 = 1511;
    pub const ACT_DOTA_CAST_ABILITY_2_ALLY: i32 = 1748;
    pub const ACT_DOTA_CAST_ABILITY_2_END: i32 = 1541;
    pub const ACT_DOTA_CAST_ABILITY_2_ES_ROLL: i32 = 1653;
    pub const ACT_DOTA_CAST_ABILITY_2_ES_ROLL_END: i32 = 1654;
    pub const ACT_DOTA_CAST_ABILITY_2_ES_ROLL_START: i32 = 1652;
    pub const ACT_DOTA_CAST_ABILITY_3: i32 = 1512;
    pub const ACT_DOTA_CAST_ABILITY_3_END: i32 = 1542;
    pub const ACT_DOTA_CAST_ABILITY_4: i32 = 1513;
    pub const ACT_DOTA_CAST_ABILITY_4_END: i32 = 1543;
    pub const ACT_DOTA_CAST_ABILITY_5: i32 = 1514;
    pub const ACT_DOTA_CAST_ABILITY_6: i32 = 1515;
    pub const ACT_DOTA_CAST_ABILITY_7: i32 = 1598;
    pub const ACT_DOTA_CAST_ABILITY_ROT: i32 = 1547;
    pub const ACT_DOTA_CAST_ALACRITY: i32 = 1585;
    pub const ACT_DOTA_CAST_ALACRITY_ORB: i32 = 1741;
    pub const ACT_DOTA_CAST_BURROW_END: i32 = 1702;
    pub const ACT_DOTA_CAST_CHAOS_METEOR: i32 = 1586;
    pub const ACT_DOTA_CAST_CHAOS_METEOR_ORB: i32 = 1742;
    pub const ACT_DOTA_CAST_COLD_SNAP: i32 = 1581;
    pub const ACT_DOTA_CAST_COLD_SNAP_ORB: i32 = 1737;
    pub const ACT_DOTA_CAST_DEAFENING_BLAST: i32 = 1590;
    pub const ACT_DOTA_CAST_DEAFENING_BLAST_ORB: i32 = 1746;
    pub const ACT_DOTA_CAST_DRAGONBREATH: i32 = 1538;
    pub const ACT_DOTA_CAST_EMP: i32 = 1584;
    pub const ACT_DOTA_CAST_EMP_ORB: i32 = 1740;
    pub const ACT_DOTA_CAST_FORGE_SPIRIT: i32 = 1588;
    pub const ACT_DOTA_CAST_FORGE_SPIRIT_ORB: i32 = 1744;
    pub const ACT_DOTA_CAST_GHOST_SHIP: i32 = 1708;
    pub const ACT_DOTA_CAST_GHOST_WALK: i32 = 1582;
    pub const ACT_DOTA_CAST_GHOST_WALK_ORB: i32 = 1738;
    pub const ACT_DOTA_CAST_ICE_WALL: i32 = 1589;
    pub const ACT_DOTA_CAST_ICE_WALL_ORB: i32 = 1745;
    pub const ACT_DOTA_CAST_LIFE_BREAK_END: i32 = 1564;
    pub const ACT_DOTA_CAST_LIFE_BREAK_START: i32 = 1563;
    pub const ACT_DOTA_CAST_REFRACTION: i32 = 1597;
    pub const ACT_DOTA_CAST_SUN_STRIKE: i32 = 1587;
    pub const ACT_DOTA_CAST_SUN_STRIKE_ORB: i32 = 1743;
    pub const ACT_DOTA_CAST_TORNADO: i32 = 1583;
    pub const ACT_DOTA_CAST_TORNADO_ORB: i32 = 1739;
    pub const ACT_DOTA_CAST_WILD_AXES_END: i32 = 1562;
    pub const ACT_DOTA_CENTAUR_STAMPEDE: i32 = 1611;
    pub const ACT_DOTA_CHANNEL_ABILITY_1: i32 = 1520;
    pub const ACT_DOTA_CHANNEL_ABILITY_2: i32 = 1521;
    pub const ACT_DOTA_CHANNEL_ABILITY_3: i32 = 1522;
    pub const ACT_DOTA_CHANNEL_ABILITY_4: i32 = 1523;
    pub const ACT_DOTA_CHANNEL_ABILITY_5: i32 = 1524;
    pub const ACT_DOTA_CHANNEL_ABILITY_6: i32 = 1525;
    pub const ACT_DOTA_CHANNEL_ABILITY_7: i32 = 1600;
    pub const ACT_DOTA_CHANNEL_END_ABILITY_1: i32 = 1526;
    pub const ACT_DOTA_CHANNEL_END_ABILITY_2: i32 = 1527;
    pub const ACT_DOTA_CHANNEL_END_ABILITY_3: i32 = 1528;
    pub const ACT_DOTA_CHANNEL_END_ABILITY_4: i32 = 1529;
    pub const ACT_DOTA_CHANNEL_END_ABILITY_5: i32 = 1530;
    pub const ACT_DOTA_CHANNEL_END_ABILITY_6: i32 = 1531;
    pub const ACT_DOTA_CHILLING_TOUCH: i32 = 1673;
    pub const ACT_DOTA_COLD_FEET: i32 = 1671;
    pub const ACT_DOTA_CONSTANT_LAYER: i32 = 1532;
    pub const ACT_DOTA_CUSTOM_TOWER_ATTACK: i32 = 1734;
    pub const ACT_DOTA_CUSTOM_TOWER_DIE: i32 = 1736;
    pub const ACT_DOTA_CUSTOM_TOWER_HIGH_FIVE: i32 = 1757;
    pub const ACT_DOTA_CUSTOM_TOWER_IDLE: i32 = 1735;
    pub const ACT_DOTA_CUSTOM_TOWER_IDLE_RARE: i32 = 1755;
    pub const ACT_DOTA_CUSTOM_TOWER_TAUNT: i32 = 1756;
    pub const ACT_DOTA_DAGON: i32 = 1651;
    pub const ACT_DOTA_DEATH_BY_SNIPER: i32 = 1642;
    pub const ACT_DOTA_DEFEAT: i32 = 1592;
    pub const ACT_DOTA_DEFEAT_START: i32 = 1711;
    pub const ACT_DOTA_DIE: i32 = 1506;
    pub const ACT_DOTA_DIE_SPECIAL: i32 = 1548;
    pub const ACT_DOTA_DISABLED: i32 = 1509;
    pub const ACT_DOTA_DP_SPIRIT_SIPHON: i32 = 1712;
    pub const ACT_DOTA_EARTHSHAKER_TOTEM_ATTACK: i32 = 1570;
    pub const ACT_DOTA_ECHO_SLAM: i32 = 1539;
    pub const ACT_DOTA_ENFEEBLE: i32 = 1674;
    pub const ACT_DOTA_ES_STONE_CALLER: i32 = 1714;
    pub const ACT_DOTA_FATAL_BONDS: i32 = 1675;
    pub const ACT_DOTA_FLAIL: i32 = 1508;
    pub const ACT_DOTA_FLEE: i32 = 1685;
    pub const ACT_DOTA_FLINCH: i32 = 1507;
    pub const ACT_DOTA_FORCESTAFF_END: i32 = 1602;
    pub const ACT_DOTA_FRUSTRATION: i32 = 1630;
    pub const ACT_DOTA_FXANIM: i32 = 1709;
    pub const ACT_DOTA_GENERIC_CHANNEL_1: i32 = 1728;
    pub const ACT_DOTA_GENERIC_CHANNEL_1_START: i32 = 1754;
    pub const ACT_DOTA_GESTURE_ACCENT: i32 = 1625;
    pub const ACT_DOTA_GESTURE_POINT: i32 = 1624;
    pub const ACT_DOTA_GREET: i32 = 1690;
    pub const ACT_DOTA_GREEVIL_BLINK_BONE: i32 = 1621;
    pub const ACT_DOTA_GREEVIL_CAST: i32 = 1617;
    pub const ACT_DOTA_GREEVIL_HOOK_END: i32 = 1620;
    pub const ACT_DOTA_GREEVIL_HOOK_START: i32 = 1619;
    pub const ACT_DOTA_GREEVIL_OVERRIDE_ABILITY: i32 = 1618;
    pub const ACT_DOTA_GS_INK_CREATURE: i32 = 1730;
    pub const ACT_DOTA_GS_SOUL_CHAIN: i32 = 1729;
    pub const ACT_DOTA_ICE_VORTEX: i32 = 1672;
    pub const ACT_DOTA_IDLE: i32 = 1500;
    pub const ACT_DOTA_IDLE_IMPATIENT: i32 = 1636;
    pub const ACT_DOTA_IDLE_IMPATIENT_SWORD_TAP: i32 = 1648;
    pub const ACT_DOTA_IDLE_RARE: i32 = 1501;
    pub const ACT_DOTA_IDLE_SLEEPING: i32 = 1622;
    pub const ACT_DOTA_IDLE_SLEEPING_END: i32 = 1639;
    pub const ACT_DOTA_INTRO: i32 = 1623;
    pub const ACT_DOTA_INTRO_LOOP: i32 = 1649;
    pub const ACT_DOTA_ITEM_DROP: i32 = 1697;
    pub const ACT_DOTA_ITEM_LOOK: i32 = 1628;
    pub const ACT_DOTA_ITEM_PICKUP: i32 = 1696;
    pub const ACT_DOTA_JAKIRO_LIQUIDFIRE_LOOP: i32 = 1575;
    pub const ACT_DOTA_JAKIRO_LIQUIDFIRE_START: i32 = 1574;
    pub const ACT_DOTA_KEZ_KATANA_IMPALE: i32 = 1770;
    pub const ACT_DOTA_KEZ_KATANA_IMPALE_FAST: i32 = 1771;
    pub const ACT_DOTA_KEZ_KATANA_ULT_CHAIN_A: i32 = 1767;
    pub const ACT_DOTA_KEZ_KATANA_ULT_CHAIN_B: i32 = 1768;
    pub const ACT_DOTA_KEZ_KATANA_ULT_END: i32 = 1769;
    pub const ACT_DOTA_KEZ_KATANA_ULT_START: i32 = 1766;
    pub const ACT_DOTA_KILLTAUNT: i32 = 1535;
    pub const ACT_DOTA_KINETIC_FIELD: i32 = 1679;
    pub const ACT_DOTA_LARGO_ULT_STRUM_FAIL: i32 = 1775;
    pub const ACT_DOTA_LARGO_ULT_STRUM_SUCCESS: i32 = 1774;
    pub const ACT_DOTA_LARGO_ULT_TOGGLE_OFF: i32 = 1778;
    pub const ACT_DOTA_LARGO_ULT_TOGGLE_ON: i32 = 1777;
    pub const ACT_DOTA_LASSO_LOOP: i32 = 1578;
    pub const ACT_DOTA_LEAP_STUN: i32 = 1658;
    pub const ACT_DOTA_LEAP_SWIPE: i32 = 1659;
    pub const ACT_DOTA_LIFESTEALER_ASSIMILATE: i32 = 1703;
    pub const ACT_DOTA_LIFESTEALER_EJECT: i32 = 1704;
    pub const ACT_DOTA_LIFESTEALER_INFEST: i32 = 1576;
    pub const ACT_DOTA_LIFESTEALER_INFEST_END: i32 = 1577;
    pub const ACT_DOTA_LIFESTEALER_OPEN_WOUNDS: i32 = 1567;
    pub const ACT_DOTA_LIFESTEALER_RAGE: i32 = 1566;
    pub const ACT_DOTA_LOADOUT: i32 = 1601;
    pub const ACT_DOTA_LOADOUT_RARE: i32 = 1683;
    pub const ACT_DOTA_LOOK_AROUND: i32 = 1643;
    pub const ACT_DOTA_MAGNUS_SKEWER_END: i32 = 1606;
    pub const ACT_DOTA_MAGNUS_SKEWER_START: i32 = 1605;
    pub const ACT_DOTA_MEDUSA_STONE_GAZE: i32 = 1607;
    pub const ACT_DOTA_MIDNIGHT_PULSE: i32 = 1676;
    pub const ACT_DOTA_MINI_TAUNT: i32 = 1681;
    pub const ACT_DOTA_MK_FUR_ARMY: i32 = 1722;
    pub const ACT_DOTA_MK_SPRING_CAST: i32 = 1723;
    pub const ACT_DOTA_MK_SPRING_END: i32 = 1719;
    pub const ACT_DOTA_MK_SPRING_SOAR: i32 = 1718;
    pub const ACT_DOTA_MK_STRIKE: i32 = 1715;
    pub const ACT_DOTA_MK_STRIKE_END: i32 = 1764;
    pub const ACT_DOTA_MK_TREE_END: i32 = 1721;
    pub const ACT_DOTA_MK_TREE_SOAR: i32 = 1720;
    pub const ACT_DOTA_MVP_SCREEN: i32 = 1776;
    pub const ACT_DOTA_NECRO_GHOST_SHROUD: i32 = 1724;
    pub const ACT_DOTA_NIAN_INTRO_LEAP: i32 = 1660;
    pub const ACT_DOTA_NIAN_PIN_END: i32 = 1657;
    pub const ACT_DOTA_NIAN_PIN_LOOP: i32 = 1656;
    pub const ACT_DOTA_NIAN_PIN_START: i32 = 1655;
    pub const ACT_DOTA_NIAN_PIN_TO_STUN: i32 = 1662;
    pub const ACT_DOTA_NIGHTSTALKER_TRANSITION: i32 = 1565;
    pub const ACT_DOTA_NOTICE: i32 = 1747;
    pub const ACT_DOTA_OVERRIDE_ABILITY_1: i32 = 1516;
    pub const ACT_DOTA_OVERRIDE_ABILITY_2: i32 = 1517;
    pub const ACT_DOTA_OVERRIDE_ABILITY_3: i32 = 1518;
    pub const ACT_DOTA_OVERRIDE_ABILITY_4: i32 = 1519;
    pub const ACT_DOTA_OVERRIDE_ARCANA: i32 = 1725;
    pub const ACT_DOTA_OVERRIDE_LOADOUT: i32 = 1751;
    pub const ACT_DOTA_PET_LEVEL: i32 = 1701;
    pub const ACT_DOTA_PET_WARD_OBSERVER: i32 = 1699;
    pub const ACT_DOTA_PET_WARD_SENTRY: i32 = 1700;
    pub const ACT_DOTA_PIERCE_THE_VEIL: i32 = 1760;
    pub const ACT_DOTA_POOF_END: i32 = 1603;
    pub const ACT_DOTA_PRESENT_ITEM: i32 = 1635;
    pub const ACT_DOTA_RATTLETRAP_BATTERYASSAULT: i32 = 1549;
    pub const ACT_DOTA_RATTLETRAP_HOOKSHOT_END: i32 = 1553;
    pub const ACT_DOTA_RATTLETRAP_HOOKSHOT_LOOP: i32 = 1552;
    pub const ACT_DOTA_RATTLETRAP_HOOKSHOT_START: i32 = 1551;
    pub const ACT_DOTA_RATTLETRAP_POWERCOGS: i32 = 1550;
    pub const ACT_DOTA_RAZE_1: i32 = 1663;
    pub const ACT_DOTA_RAZE_2: i32 = 1664;
    pub const ACT_DOTA_RAZE_3: i32 = 1665;
    pub const ACT_DOTA_RELAX_END: i32 = 1610;
    pub const ACT_DOTA_RELAX_LOOP: i32 = 1609;
    pub const ACT_DOTA_RELAX_LOOP_END: i32 = 1634;
    pub const ACT_DOTA_RELAX_START: i32 = 1608;
    pub const ACT_DOTA_ROQUELAIRE_LAND: i32 = 1615;
    pub const ACT_DOTA_ROQUELAIRE_LAND_IDLE: i32 = 1616;
    pub const ACT_DOTA_RUN: i32 = 1502;
    pub const ACT_DOTA_RUN_RARE: i32 = 1761;
    pub const ACT_DOTA_SAND_KING_BURROW_IN: i32 = 1568;
    pub const ACT_DOTA_SAND_KING_BURROW_OUT: i32 = 1569;
    pub const ACT_DOTA_SHADOW_VAULT: i32 = 1765;
    pub const ACT_DOTA_SHAKE: i32 = 1687;
    pub const ACT_DOTA_SHALLOW_GRAVE: i32 = 1670;
    pub const ACT_DOTA_SHARPEN_WEAPON: i32 = 1637;
    pub const ACT_DOTA_SHARPEN_WEAPON_OUT: i32 = 1638;
    pub const ACT_DOTA_SHOPKEEPER_PET_INTERACT: i32 = 1695;
    pub const ACT_DOTA_SHRUG: i32 = 1633;
    pub const ACT_DOTA_SHUFFLE_L: i32 = 1749;
    pub const ACT_DOTA_SHUFFLE_R: i32 = 1750;
    pub const ACT_DOTA_SLARK_POUNCE: i32 = 1604;
    pub const ACT_DOTA_SLEEPING_END: i32 = 1626;
    pub const ACT_DOTA_SLIDE: i32 = 1726;
    pub const ACT_DOTA_SLIDE_LOOP: i32 = 1727;
    pub const ACT_DOTA_SPAWN: i32 = 1534;
    pub const ACT_DOTA_SPIRIT_BREAKER_CHARGE_END: i32 = 1594;
    pub const ACT_DOTA_SPIRIT_BREAKER_CHARGE_POSE: i32 = 1593;
    pub const ACT_DOTA_STARTLE: i32 = 1629;
    pub const ACT_DOTA_STATIC_STORM: i32 = 1680;
    pub const ACT_DOTA_SWIM: i32 = 1684;
    pub const ACT_DOTA_SWIM_IDLE: i32 = 1688;
    pub const ACT_DOTA_TAUNT: i32 = 1536;
    pub const ACT_DOTA_TAUNT_SNIPER: i32 = 1641;
    pub const ACT_DOTA_TAUNT_SPECIAL: i32 = 1752;
    pub const ACT_DOTA_TELEPORT: i32 = 1595;
    pub const ACT_DOTA_TELEPORT_COOP_END: i32 = 1693;
    pub const ACT_DOTA_TELEPORT_COOP_EXIT: i32 = 1694;
    pub const ACT_DOTA_TELEPORT_COOP_START: i32 = 1691;
    pub const ACT_DOTA_TELEPORT_COOP_WAIT: i32 = 1692;
    pub const ACT_DOTA_TELEPORT_END: i32 = 1596;
    pub const ACT_DOTA_TELEPORT_END_REACT: i32 = 1632;
    pub const ACT_DOTA_TELEPORT_REACT: i32 = 1631;
    pub const ACT_DOTA_TELEPORT_START: i32 = 1753;
    pub const ACT_DOTA_THIRST: i32 = 1537;
    pub const ACT_DOTA_THUNDER_STRIKE: i32 = 1678;
    pub const ACT_DOTA_TINKER_REARM1: i32 = 1555;
    pub const ACT_DOTA_TINKER_REARM2: i32 = 1556;
    pub const ACT_DOTA_TINKER_REARM3: i32 = 1557;
    pub const ACT_DOTA_TRANSITION: i32 = 1731;
    pub const ACT_DOTA_TRANSITION_IDLE: i32 = 1759;
    pub const ACT_DOTA_TRICKS_END: i32 = 1713;
    pub const ACT_DOTA_TROT: i32 = 1686;
    pub const ACT_DOTA_UNDYING_DECAY: i32 = 1666;
    pub const ACT_DOTA_UNDYING_SOUL_RIP: i32 = 1667;
    pub const ACT_DOTA_UNDYING_TOMBSTONE: i32 = 1668;
    pub const ACT_DOTA_UNICYCLE: i32 = 1772;
    pub const ACT_DOTA_UNICYCLE_END: i32 = 1773;
    pub const ACT_DOTA_VERSUS: i32 = 1716;
    pub const ACT_DOTA_VICTORY: i32 = 1591;
    pub const ACT_DOTA_VICTORY_START: i32 = 1710;
    pub const ACT_DOTA_VIPER_DIVE: i32 = 1762;
    pub const ACT_DOTA_VIPER_DIVE_END: i32 = 1763;
    pub const ACT_DOTA_WAIT_IDLE: i32 = 1689;
    pub const ACT_DOTA_WEAVERBUG_ATTACH: i32 = 1561;
    pub const ACT_DOTA_WHEEL_LAYER: i32 = 1571;
    pub const ACT_DOTA_WHIRLING_AXES_RANGED: i32 = 1669;
    pub const ACT_MIRANA_LEAP_END: i32 = 1544;
    pub const ACT_STORM_SPIRIT_OVERLOAD_RUN_OVERRIDE: i32 = 1554;
    pub const ACT_TINY_AVALANCHE: i32 = 1558;
    pub const ACT_TINY_GROWL: i32 = 1560;
    pub const ACT_TINY_TOSS: i32 = 1559;
    pub const ACT_WAVEFORM_END: i32 = 1546;
    pub const ACT_WAVEFORM_START: i32 = 1545;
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
    pub const DOTA_ATTACK_RECORD_CANNOT_FAIL: i32 = 6;
    pub const DOTA_ATTACK_RECORD_FAIL_BLOCKED_BY_OBSTRUCTION: i32 = 7;
    pub const DOTA_ATTACK_RECORD_FAIL_NO: i32 = 0;
    pub const DOTA_ATTACK_RECORD_FAIL_SOURCE_MISS: i32 = 2;
    pub const DOTA_ATTACK_RECORD_FAIL_TARGET_EVADED: i32 = 3;
    pub const DOTA_ATTACK_RECORD_FAIL_TARGET_INVULNERABLE: i32 = 4;
    pub const DOTA_ATTACK_RECORD_FAIL_TARGET_OUT_OF_RANGE: i32 = 5;
    pub const DOTA_ATTACK_RECORD_FAIL_TERRAIN_MISS: i32 = 1;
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
    pub const QUEST_NUM_TEXT_REPLACE_VALUES: i32 = 4;
    pub const QUEST_TEXT_REPLACE_VALUE_CURRENT_VALUE: i32 = 0;
    pub const QUEST_TEXT_REPLACE_VALUE_REWARD: i32 = 3;
    pub const QUEST_TEXT_REPLACE_VALUE_ROUND: i32 = 2;
    pub const QUEST_TEXT_REPLACE_VALUE_TARGET_VALUE: i32 = 1;
    pub const SUBQUEST_NUM_TEXT_REPLACE_VALUES: i32 = 2;
    pub const SUBQUEST_TEXT_REPLACE_VALUE_CURRENT_VALUE: i32 = 0;
    pub const SUBQUEST_TEXT_REPLACE_VALUE_TARGET_VALUE: i32 = 1;
}
