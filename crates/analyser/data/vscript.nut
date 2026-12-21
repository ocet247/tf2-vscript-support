/**
 * TF2 VScript Signatures
 * Generated from https://developer.valvesoftware.com/wiki/Team_Fortress_2/Scripting/Script_Functions
 * Only for reference, do not modify
 * @native
 */

/**
 * Script handle class for entities. All entities have a script handle using this class,
 * sometimes as one of its subclasses.
 * @type {class}
 */
class CBaseEntity {
    /**
     * @type {function}
     * @param {string} key
     * @param {float} value
     * @returns {bool}
     * @deprecated Behaves the same as `KeyValueFromFloat`, use that instead.
     */
    function __KeyValueFromFloat(key, value);

    /**
     * @type {function}
     * @param {string} key
     * @param {integer} value
     * @returns {bool}
     * @deprecated Behaves the same as `KeyValueFromInt`, use that instead.
     */
    function __KeyValueFromInt(key, value);

    /**
     * @type {function}
     * @param {string} key
     * @param {string} value
     * @returns {bool}
     * @deprecated Behaves the same as `KeyValueFromString`, use that instead.
     */
    function __KeyValueFromString(key, value);

    /**
     * @type {function}
     * @param {string} key
     * @param {Vector} value
     * @returns {bool}
     * @deprecated Behaves the same as `KeyValueFromVector`, use that instead.
     */
    function __KeyValueFromVector(key, value);

    /**
     * Generate a synchronous I/O event. Unlike `EntFireByHandle`, this is processed immediately.
     * @type {function}
     * @param {input} input
     * @param {string|null} param
     * @param {CBaseEntity|null} activator
     * @param {CBaseEntity|null} caller
     * @returns {bool} `false` if input is a `null`/empty string, or if the input wasn't handled.
     */
    function AcceptInput(input, param, activator, caller);

    /**
     * Adds the supplied flags to the Entity Flags in the entity. (`m_iEFlags` datamap)
     *
     * **Note**: Adding `EFL_KILLME` will make the entity unkillable, even on round resets, until the flag is removed.
     * @type {function}
     * @param {integer} flags See [Constants.FPlayer](https://developer.valvesoftware.com/wiki/Team_Fortress_2/Scripting/Script_Functions/Constants#FPlayer)
     */
    function AddEFlags(flags);

    /**
     * Adds the supplied flags to another separate player-related entity flags system in the entity. (`m_fFlags` datamap)
     * @type {function}
     * @param {integer} flags See [Constants.FPlayer](https://developer.valvesoftware.com/wiki/Team_Fortress_2/Scripting/Script_Functions/Constants#FPlayer)
     */
    function AddFlag(flags);

    /**
     * Adds the supplied flags to the Solid Flags in the entity. (`m_Collision.m_usSolidFlags` datamap)
     * @type {function}
     * @param {integer} flags See [Constants.FSolid](https://developer.valvesoftware.com/wiki/Team_Fortress_2/Scripting/Script_Functions/Constants#FSolid)
     */
    function AddSolidFlags(flags);

    /**
     * Apply a Velocity Impulse as a world space impulse vector.
     * Works for most physics-based objects including dropped weapons and even dropped Sandviches.
     * @type {function}
     * @param {Vector} impulse
     */
    function ApplyAbsVelocityImpulse(impulse);

    /**
     * Apply an Angular Velocity Impulse in entity local space.
     * The direction of the input vector is the rotation axis, and the length is the magnitude of the impulse.
     * @type {function}
     * @param {Vector} impulse
     */
    function ApplyLocalAngularVelocityImpulse(impulse);

    /**
     * Acts like the `BecomeRagdoll` input, with the required impulse value applied as a force on the ragdoll.
     * Does NOT spawn a prop_ragdoll or any other entity.
     *
     * **Warning**: These are a special group of ragdolls that never disappear by default.
     * @type {function}
     * @param {Vector} impulse
     * @returns {bool}
     */
    function BecomeRagdollOnClient(impulse);

    /**
     * Sets the player-related entity flags to 0 on an entity, clearing them.
     * @type {function}
     */
    function ClearFlags();

    /**
     * Sets Solid Flags to 0 on an entity, clearing them.
     * @type {function}
     */
    function ClearSolidFlags();

    /**
     * Adds an I/O connection that will call the named function when the specified output fires.
     * @type {function}
     * @param {string} output_name
     * @param {string} function_name
     */
    function ConnectOutput(output_name, function_name);

    /**
     * Removes the entity. Simply calls `UTIL_Remove`.
     * @type {function}
     */
    function Destroy();

    /**
     * Disable drawing and transmitting the entity to clients. (adds `EF_NODRAW`)
     * @type {function}
     */
    function DisableDraw();

    /**
     * Removes a connected script function from an I/O event.
     * @type {function}
     * @param {string} output_name
     * @param {string} function_name
     */
    function DisconnectOutput(output_name, function_name);

    /**
     * Alternative dispatch spawn, same as the one in `CEntities`, for convenience.
     *
     * **Note**: Calling this on players will cause them to respawn.
     * @type {function}
     */
    function DispatchSpawn();

    /**
     * Plays a sound from this entity. The sound must be precached first for it to play.
     *
     * **Warning**: Looping sounds will not stop on the entity when it's destroyed and will persist forever!
     * @type {function}
     * @param {string} sound_name
     */
    function EmitSound(sound_name);

    /**
     * Enable drawing and transmitting the entity to clients. (removes `EF_NODRAW`)
     * @type {function}
     */
    function EnableDraw();

    /**
     * Returns the entity index.
     * @type {function}
     * @returns {integer}
     * @nodiscard
     */
    function entindex();

    /**
     * Returns the entity's eye angles. Acts like `GetAbsAngles` if the entity does not support it.
     * @type {function}
     * @returns {QAngle}
     * @nodiscard
     */
    function EyeAngles();

    /**
     * Get vector to eye position - absolute coords. Acts like `GetOrigin` if the entity does not support it.
     * @type {function}
     * @returns {Vector}
     * @nodiscard
     */
    function EyePosition();

    /**
     * Returns the most-recent entity parented to this one.
     * @type {function}
     * @returns {CBaseEntity|null}
     * @nodiscard
     */
    function FirstMoveChild();

    /**
     * Get the entity's pitch, yaw, and roll as `QAngle`.
     * @type {function}
     * @returns {QAngle}
     * @nodiscard
     */
    function GetAbsAngles();

    /**
     * Returns the current absolute velocity of the entity.
     * @type {function}
     * @returns {Vector}
     * @nodiscard
     */
    function GetAbsVelocity();

    /**
     * Get the entity's pitch, yaw, and roll as `Vector`.
     * @type {function}
     * @returns {Vector}
     * @nodiscard
     * @deprecated Use `GetAbsAngles` that returns a `QAngle` instead
     */
    function GetAngles();

    /**
     * Get the local angular velocity - returns a `Vector` of pitch, yaw, and roll.
     * @type {function}
     * @returns {Vector}
     * @nodiscard
     */
    function GetAngularVelocity();

    /**
     * Returns any constant velocity currently being imparted onto the entity.
     * @type {function}
     * @returns {Vector}
     * @nodiscard
     */
    function GetBaseVelocity();

    /**
     * Get a vector containing max bounds, centered on object.
     * @type {function}
     * @returns {Vector}
     * @nodiscard
     */
    function GetBoundingMaxs();

    /**
     * Get a vector containing max bounds, centered on object, taking the object's orientation into account.
     * @type {function}
     * @returns {Vector}
     * @nodiscard
     */
    function GetBoundingMaxsOriented();

    /**
     * Get a vector containing min bounds, centered on object.
     * @type {function}
     * @returns {Vector}
     * @nodiscard
     */
    function GetBoundingMins();

    /**
     * Get a vector containing min bounds, centered on object, taking the object's orientation into account.
     * @type {function}
     * @returns {Vector}
     * @nodiscard
     */
    function GetBoundingMinsOriented();

    /**
     * Gets center point of the entity in world coordinates.
     * @type {function}
     * @returns {Vector}
     * @nodiscard
     */
    function GetCenter();

    /**
     * @type {function}
     * @returns {classname}
     * @nodiscard
     */
    function GetClassname();

    /**
     * Gets the current collision group of the entity.
     * @type {function}
     * @returns {integer} See [Constants.ECollisionGroup](https://developer.valvesoftware.com/wiki/Team_Fortress_2/Scripting/Script_Functions/Constants#ECollisionGroup)
     * @nodiscard
     */
    function GetCollisionGroup();

    /**
     * Get the entity's engine flags.
     * @type {function}
     * @returns {integer} See [Constants.FEntityEFlags](https://developer.valvesoftware.com/wiki/Team_Fortress_2/Scripting/Script_Functions/Constants#FEntityEFlags)
     * @nodiscard
     */
    function GetEFlags();

    /**
     * Get the entity's flags.
     * @type {function}
     * @returns {integer} See [Constants.FPlayer](https://developer.valvesoftware.com/wiki/Team_Fortress_2/Scripting/Script_Functions/Constants#FPlayer)
     * @nodiscard
     */
    function GetFlags();

    /**
     * Get the entity as an `EHANDLE`.
     * @type {function}
     * @returns {instance}
     * @nodiscard
     * @deprecated Leftover from earlier versions of VScript.
     */
    function GetEntityHandle();

    /**
     * @type {function}
     * @returns {integer}
     * @nodiscard
     */
    function GetEntityIndex();

    /**
     * Get the forward vector of the entity.
     *
     * **Note**: If you intend to get a player's eye forward vector, use `EyeAngles().Forward()` instead.
     * @type {function}
     * @returns {Vector}
     * @nodiscard
     */
    function GetForwardVector();

    /**
     * Get PLAYER friction, ignored for objects.
     * @type {function}
     * @returns {float}
     * @nodiscard
     */
    function GetFriction();

    /**
     * @type {function}
     * @returns {float}
     * @nodiscard
     */
    function GetGravity();

    /**
     * @type {function}
     * @returns {integer}
     * @nodiscard
     */
    function GetHealth();

    /**
     * Get the right vector of the entity.
     * @type {function}
     * @returns {Vector}
     * @nodiscard
     * @deprecated This is purely for compatibility, use `GetLeftVector` instead
     */
    function GetLeftVector();

    /**
     * @type {function}
     * @returns {QAngle}
     * @nodiscard
     */
    function GetLocalAngles();

    /**
     * @type {function}
     * @returns {Vector}
     * @nodiscard
     */
    function GetLocalOrigin();

    /**
     * Get Entity relative velocity.
     * @type {function}
     * @returns {Vector}
     * @nodiscard
     */
    function GetLocalVelocity();

    /**
     * @type {function}
     * @returns {integer}
     * @nodiscard
     */
    function GetMaxHealth();

    /**
     * Get a KeyValue class instance on this entity's model.
     * @type {function}
     * @returns {CScriptKeyValues}
     * @nodiscard
     */
    function GetModelKeyValues();

    /**
     * Returns the name of the model.
     * @type {function}
     * @returns {string}
     * @nodiscard
     */
    function GetModelName();

    /**
     * If in hierarchy, retrieves the entity's parent.
     * @type {function}
     * @returns {CBaseEntity|null}
     * @nodiscard
     */
    function GetMoveParent();

    /**
     * @type {function}
     * @returns {integer}
     * @nodiscard
     */
    function GetMoveType();

    /**
     * Get entity's targetname.
     * @type {function}
     * @returns {string}
     * @nodiscard
     */
    function GetName();

    /**
     * This is `GetAbsOrigin` with a funny script name for some reason.
     * @type {function}
     * @returns {Vector}
     * @nodiscard
     */
    function GetOrigin();

    /**
     * Gets this entity's owner.
     *
     * **Note**: This is a wrapper for `m_hOwnerEntity` netprop.
     * @type {function}
     * @returns {CBaseEntity|null}
     * @nodiscard
     */
    function GetOwner();

    /**
     * @type {function}
     * @returns {Vector}
     * @nodiscard
     */
    function GetPhysAngularVelocity();

    /**
     * @type {function}
     * @returns {Vector}
     * @nodiscard
     */
    function GetPhysVelocity();

    /**
     * Get the entity name stripped of template unique decoration.
     * @type {function}
     * @returns {string}
     * @nodiscard
     */
    function GetPreTemplateName();

    /**
     * Get the right vector of the entity.
     * @type {function}
     * @returns {Vector}
     * @nodiscard
     */
    function GetRightVector();

    /**
     * If in hierarchy, walks up the hierarchy to find the root parent.
     * @type {function}
     * @returns {CBaseEntity|null}
     * @nodiscard
     */
    function GetRootMoveParent();

    /**
     * Retrieve the unique identifier used to refer to the entity within the scripting system.
     * @type {function}
     * @returns {string}
     * @nodiscard
     */
    function GetScriptId();

    /**
     * Retrieve the script-side data associated with an entity.
     * @type {function}
     * @returns {table|null}
     * @nodiscard
     */
    function GetScriptScope() {
        return {
            /** @type {this} */
            self = null
            /** @type {string} */
            __vname = null
            /** @type {integer} */
            __vrefs = null
        }
    }

    /**
     * Retrieve the name of the current script think func.
     * @type {function}
     * @returns {string}
     * @nodiscard
     */
    function GetScriptThinkFunc();

    /**
     * @type {function}
     * @returns {integer} See [Constants.ESolidType](https://developer.valvesoftware.com/wiki/Team_Fortress_2/Scripting/Script_Functions/Constants#ESolidType)
     * @nodiscard
     */
    function GetSolid();

    /**
     * Returns float duration of the sound.
     *
     * **Warning**: Does not work on dedicated servers.
     * @type {function}
     * @param {string} sound_name
     * @param {string|null} actor_model_name Optional and can be left empty.
     * @returns {float}
     * @nodiscard
     */
    function GetSoundDuration(sound_name, actor_model_name);

    /**
     * @type {function}
     * @returns {integer} See [Constants.ETFTeam](https://developer.valvesoftware.com/wiki/Team_Fortress_2/Scripting/Script_Functions/Constants#ETFTeam)
     * @nodiscard
     */
    function GetTeam();

    /**
     * Get the up vector of the entity.
     * @type {function}
     * @returns {Vector}
     * @nodiscard
     */
    function GetUpVector();

    /**
     * @type {function}
     * @returns {Vector}
     * @nodiscard
     * @deprecated Use `GetAbsVelocity` instead
     */
    function GetVelocity();

    /**
     * This function tells you how much of the entity is underwater.
     * @type {function}
     * @returns {integer} `0`=not underwater, `1`=feet, `2`=waist, `3`=head.
     * @nodiscard
     */
    function GetWaterLevel();

    /**
     * Returns the type of water the entity is currently submerged in.
     * @type {function}
     * @returns {integer} 32=water, 16=slime.
     * @nodiscard
     */
    function GetWaterType();

    /**
     * Am I alive?
     * @type {function}
     * @returns {bool}
     * @nodiscard
     */
    function IsAlive();

    /**
     * @type {function}
     * @param {integer} flag See [Constants.FEntityEFlags](https://developer.valvesoftware.com/wiki/Team_Fortress_2/Scripting/Script_Functions/Constants#FEntityEFlags)
     * @nodiscard
     * @returns {bool}
     */
    function IsEFlagSet(flag);

    /**
     * Checks whether the entity is a player or not.
     * @type {function}
     * @nodiscard
     * @returns {bool}
     */
    function IsPlayer();

    /**
     * @type {function}
     * @nodiscard
     * @returns {bool}
     */
    function IsSolid();

    /**
     * @type {function}
     * @param {integer} flag See [Constants.FSolid](https://developer.valvesoftware.com/wiki/Team_Fortress_2/Scripting/Script_Functions/Constants#FSolid)
     * @nodiscard
     * @returns {bool}
     */
    function IsSolidFlagSet(flag);

    /**
     * Checks whether the entity still exists.
     * Useful when storing entity handles and needing to check if the entity was not deleted.
     * @type {function}
     * @nodiscard
     * @returns {bool}
     */
    function IsValid();

    /**
     * Executes KeyValue with a float.
     *
     * **Warning**: Does not update the internal network state of the entity.
     * @type {function}
     * @param {string} key
     * @param {float} value
     * @returns {bool}
     */
    function KeyValueFromFloat(key, value);

    /**
     * Executes KeyValue with an int.
     *
     * **Warning**: Does not update the internal network state of the entity.
     * @type {function}
     * @param {string} key
     * @param {integer} value
     * @returns {bool}
     */
    function KeyValueFromInt(key, value);

    /**
     * Executes KeyValue with a string.
     *
     * **Warning**: Does not update the internal network state of the entity.
     * @type {function}
     * @param {string} key
     * @param {string} value
     * @returns {bool}
     */
    function KeyValueFromString(key, value);

    /**
     * Executes KeyValue with a vector.
     *
     * **Warning**: Does not update the internal network state of the entity.
     * @type {function}
     * @param {string} key
     * @param {Vector} value
     * @returns {bool}
     */
    function KeyValueFromVector(key, value);

    /**
     * Removes the entity. Equivalent of firing the Kill I/O input, but instantaneous.
     *
     * **Warning**: This clears the owner entity before removing.
     * @type {function}
     */
    function Kill();

    /**
     * Returns the entity's local eye angles.
     * @type {function}
     * @returns {QAngle}
     * @nodiscard
     */
    function LocalEyeAngles();

    /**
     * Returns the next entity parented with the entity.
     * @type {function}
     * @returns {CBaseEntity|null}
     * @nodiscard
     */
    function NextMovePeer();

    /**
     * Precache a model (.mdl) or sprite (.vmt). The extension must be specified.
     * @type {function}
     * @param {string} model_name
     */
    function PrecacheModel(model_name);

    /**
     * Precache a soundscript or raw WAV/MP3 sound. Same as `PrecacheSoundScript`.
     * @type {function}
     * @param {string} sound_script
     */
    function PrecacheScriptSound(sound_script);

    /**
     * Precache a soundscript or raw WAV/MP3 sound. Same as `PrecacheScriptSound`.
     * @type {function}
     * @param {string} sound_script
     */
    function PrecacheSoundScript(sound_script);

    /**
     * @type {function}
     * @param {integer} flags See [Constants.FEntityEFlags](https://developer.valvesoftware.com/wiki/Team_Fortress_2/Scripting/Script_Functions/Constants#FEntityEFlags)
     */
    function RemoveEFlags(flags);

    /**
     * @type {function}
     * @param {integer} flags See [Constants.FPlayer](https://developer.valvesoftware.com/wiki/Team_Fortress_2/Scripting/Script_Functions/Constants#FPlayer)
     */
    function RemoveFlag(flags);

    /**
     * @type {function}
     * @param {integer} flags See [Constants.FSolid](https://developer.valvesoftware.com/wiki/Team_Fortress_2/Scripting/Script_Functions/Constants#FSolid)
     */
    function RemoveSolidFlags(flags);

    /**
     * Set entity pitch, yaw, roll as `QAngle`. Does not work on players, use `SnapEyeAngles` instead.
     * @type {function}
     * @param {QAngle} angles
     */
    function SetAbsAngles(angles);

    /**
     * Sets the current absolute velocity of the entity.
     * Does nothing on VPhysics objects, use `SetPhysVelocity` instead.
     * @type {function}
     * @param {Vector} velocity
     */
    function SetAbsVelocity(velocity);

    /**
     * Sets the absolute origin of the entity.
     * @type {function}
     * @param {Vector} origin
     */
    function SetAbsOrigin(origin);

    /**
     * Sets entity angles.
     * @type {function}
     * @param {float} pitch
     * @param {float} yaw
     * @param {float} roll
     * @deprecated Use `SetAbsAngles` instead
     */
    function SetAngles(pitch, yaw, roll);

    /**
     * Set the local angular velocity.
     * @type {function}
     * @param {float} pitch
     * @param {float} yaw
     * @param {float} roll
     */
    function SetAngularVelocity(pitch, yaw, roll);

    /**
     * Set the current collision group of the entity.
     * @type {function}
     * @param {integer} group See [Constants.ECollisionGroup](https://developer.valvesoftware.com/wiki/Team_Fortress_2/Scripting/Script_Functions/Constants#ECollisionGroup)
     */
    function SetCollisionGroup(group);

    /**
     * Enables drawing if you pass `true`, disables drawing if you pass `false`.
     * @type {function}
     * @param {bool} toggle
     */
    function SetDrawEnabled(toggle);

    /**
     * @type {function}
     * @param {integer} flags See [Constants.FEntityEFlags](https://developer.valvesoftware.com/wiki/Team_Fortress_2/Scripting/Script_Functions/Constants#FEntityEFlags)
     */
    function SetEFlags(flags);

    /**
     * Set the orientation of the entity to have this forward vector.
     * @type {function}
     * @param {Vector} forward
     */
    function SetForwardVector(forward);

    /**
     * @type {function}
     * @param {float} friction
     */
    function SetFriction(friction);

    /**
     * Sets a multiplier for gravity. 1 is default gravity.
     *
     * **Note**: `0` gravity will not work, use `0.000001` as a workaround.
     * @type {function}
     * @param {float} gravity
     */
    function SetGravity(gravity);

    /**
     * @type {function}
     * @param {integer|float} health
     */
    function SetHealth(health);

    /**
     * @type {function}
     * @param {QAngle} angles
     */
    function SetLocalAngles(angles);

    /**
     * @type {function}
     * @param {Vector} origin
     */
    function SetLocalOrigin(origin);

    /**
     * Sets the maximum health this entity can have. Does not update the current health.
     *
     * **Note**: Does nothing on players.
     * @type {function}
     * @param {integer} health
     */
    function SetMaxHealth(health);

    /**
     * Set a model for this entity.
     *
     * **Warning**: Make sure the model was already precached before using this function or the game will crash!
     * @type {function}
     * @param {string|null} model_name
     */
    function SetModel(model_name);

    /**
     * @type {function}
     * @param {integer} movetype See [Constants.EMoveType](https://developer.valvesoftware.com/wiki/Team_Fortress_2/Scripting/Script_Functions/Constants#EMoveType)
     * @param {integer} movecollide See [Constants.EMoveCollide](https://developer.valvesoftware.com/wiki/Team_Fortress_2/Scripting/Script_Functions/Constants#EMoveCollide)
     */
    function SetMoveType(movetype, movecollide);

    /**
     * @type {function}
     * @param {Vector} origin
     * @deprecated Use `SetAbsOrigin` instead
     */
    function SetOrigin(origin);

    /**
     * Sets this entity's owner.
     *
     * **Note**: This is a wrapper for `m_hOwnerEntity` netprop.
     * @type {function}
     * @param {CBaseEntity|null} entity
     */
    function SetOwner(entity);

    /**
     * @type {function}
     * @param {Vector} angular_velocity
     */
    function SetPhysAngularVelocity(angular_velocity);

    /**
     * @type {function}
     * @param {Vector} velocity
     */
    function SetPhysVelocity(velocity);

    /**
     * Sets the bounding box's scale for this entity.
     *
     * **Warning**: If any component of `mins`/`maxs` is backwards, the engine will exit with a fatal error.
     * @type {function}
     * @param {Vector} mins
     * @param {Vector} maxs
     */
    function SetSize(mins, maxs);

    /**
     * @type {function}
     * @param {integer} solid See [Constants.ESolidType](https://developer.valvesoftware.com/wiki/Team_Fortress_2/Scripting/Script_Functions/Constants#ESolidType)
     */
    function SetSolid(solid);

    /**
     * @type {function}
     * @param {integer} flags See [Constants.FSolid](https://developer.valvesoftware.com/wiki/Team_Fortress_2/Scripting/Script_Functions/Constants#FSolid)
     */
    function SetSolidFlags(flags);

    /**
     * Sets entity team.
     *
     * **Note**: Use `ForceChangeTeam` on players instead.
     * @type {function}
     * @param {integer} team See [Constants.ETFTeam](https://developer.valvesoftware.com/wiki/Team_Fortress_2/Scripting/Script_Functions/Constants#ETFTeam)
     */
    function SetTeam(team);

    /**
     * @type {function}
     * @param {Vector} velocity
     * @deprecated Use `SetAbsVelocity` instead
     */
    function SetVelocity(velocity);

    /**
     * Sets how much of the entity is underwater.
     * @type {function}
     * @param {integer} water_level See [Constants.WATERLEVEL](https://developer.valvesoftware.com/wiki/Team_Fortress_2/Scripting/Script_Functions/Constants#WATERLEVEL)
     *                              (`0`=not underwater, `1`=feet, `2`=waist, `3`=head)
     */
    function SetWaterLevel(water_level);

    /**
     * Set the type of water the entity is currently submerged in.
     * @type {function}
     * @param {integer} water_type `32`=water, `16`=slime.
     */
    function SetWaterType(water_type);

    /**
     * Stops a sound on this entity.
     * @type {function}
     * @param {string} sound_name
     */
    function StopSound(sound_name);

    /**
     * Deals damage to the entity.
     * @type {function}
     * @param {float} damage
     * @param {integer} damage_type See [Constants.FDmgType](https://developer.valvesoftware.com/wiki/Team_Fortress_2/Scripting/Script_Functions/Constants#FDmgType)
     * @param {CBaseEntity|null} attacker
     */
    function TakeDamage(damage, damage_type, attacker);

    /**
     * Extended version of TakeDamage.
     *
     * **Note**: If `damage_force` is `Vector(0,0,0)`, the game will automatically calculate it.
     * @type {function}
     * @param {CBaseEntity|null} inflictor
     * @param {CBaseEntity|null} attacker
     * @param {CBaseEntity|null} weapon
     * @param {Vector} damage_force
     * @param {Vector} damage_position
     * @param {float} damage
     * @param {integer} damage_type See [Constants.FDmgType](https://developer.valvesoftware.com/wiki/Team_Fortress_2/Scripting/Script_Functions/Constants#FDmgType)
     */
    function TakeDamageEx(inflictor, attacker, weapon, damage_force, damage_position, damage, damage_type);

    /**
     * Extended version of `TakeDamageEx` that can apply a custom damage type.
     * @type {function}
     * @param {CBaseEntity|null} inflictor
     * @param {CBaseEntity|null} attacker
     * @param {CBaseEntity|null} weapon
     * @param {Vector} damage_force
     * @param {Vector} damage_position
     * @param {float} damage
     * @param {integer} damage_type See [Constants.FDmgType](https://developer.valvesoftware.com/wiki/Team_Fortress_2/Scripting/Script_Functions/Constants#FDmgType)
     * @param {integer} custom_damage_type See [Constants.ETFDmgCustom](https://developer.valvesoftware.com/wiki/Team_Fortress_2/Scripting/Script_Functions/Constants#ETFDmgCustom)
     */
    function TakeDamageCustom(inflictor, attacker, weapon, damage_force, damage_position, damage, damage_type, custom_damage_type);

    /**
     * Teleports this entity. Set bools to `false` for properties you want unchanged.
     * @type {function}
     * @param {bool} use_origin
     * @param {Vector} origin
     * @param {bool} use_angles
     * @param {QAngle} angles
     * @param {bool} use_velocity
     * @param {Vector} velocity
     */
    function Teleport(use_origin, origin, use_angles, angles, use_velocity, velocity);

    /**
     * Clear the current script scope for this entity.
     * @type {function}
     */
    function TerminateScriptScope();

    /**
     * @type {function}
     * @param {integer} flags See [Constants.FPlayer](https://developer.valvesoftware.com/wiki/Team_Fortress_2/Scripting/Script_Functions/Constants#FPlayer)
     */
    function ToggleFlag(flags);

    /**
     * Create a script scope for an entity if it doesn't already exist.
     * @type {function}
     * @returns {bool}
     */
    function ValidateScriptScope();
}

/**
 * Script handle class for animatable entities, such as props.
 * @type {class}
 */
class CBaseAnimating extends CBaseEntity {
    /**
     * Retrieve the script-side data associated with an entity.
     * @override
     * @type {function}
     * @returns {table|null}
     * @nodiscard
     */
    function GetScriptScope() {
        return {
            /** @type {this} */
            self = null
            /** @type {string} */
            __vname = null
            /** @type {integer} */
            __vrefs = null
        }
    }

    /**
     * Dispatch animation events to a `CBaseAnimating` entity.
     * @type {function}
     * @param {CBaseAnimating} entity
     */
    function DispatchAnimEvents(entity);

    /**
     * Find a bodygroup ID by name.
     * @type {function}
     * @param {string} name
     * @returns {integer} `-1` if the bodygroup does not exist.
     * @nodiscard
     */
    function FindBodygroupByName(name);

    /**
     * Get an attachment's angles as a `QAngle`, by ID.
     * @type {function}
     * @param {integer} id
     * @returns {QAngle}
     * @nodiscard
     */
    function GetAttachmentAngles(id);

    /**
     * Get an attachment's parent bone index by ID.
     * @type {function}
     * @param {integer} id
     * @returns {integer}
     * @nodiscard
     */
    function GetAttachmentBone(id);

    /**
     * Get an attachment's origin as a `Vector`, by ID.
     * @type {function}
     * @param {integer} id
     * @returns {Vector}
     * @nodiscard
     */
    function GetAttachmentOrigin(id);

    /**
     * Get the bodygroup value by bodygroup ID.
     * @type {function}
     * @param {integer} id
     * @returns {integer}
     * @nodiscard
     */
    function GetBodygroup(id);

    /**
     * Get the bodygroup's name by ID.
     * @type {function}
     * @param {integer} id
     * @returns {string}
     * @nodiscard
     */
    function GetBodygroupName(id);

    /**
     * Get the bodygroup's name by group and part.
     * @type {function}
     * @param {integer} group
     * @param {integer} part
     * @returns {string}
     * @nodiscard
     */
    function GetBodygroupPartName(group, part);

    /**
     * Get the bone's angles as a `QAngle`, by ID.
     *
     * **Warning**: Bone transforms are cached; setting new sequences may cause stale bone data.
     * @type {function}
     * @param {integer} id
     * @returns {QAngle}
     * @nodiscard
     */
    function GetBoneAngles(id);

    /**
     * Get the bone's origin `Vector` by ID.
     *
     * **Warning**: Bone transforms are cached; setting new sequences may cause stale bone data.
     * @type {function}
     * @param {integer} id
     * @returns {Vector}
     * @nodiscard
     */
    function GetBoneOrigin(id);

    /**
     * Gets the model's current animation cycle rate. Ranges from `0.0` to `1.0`.
     * @type {function}
     * @returns {float}
     * @nodiscard
     */
    function GetCycle();

    /**
     * Get the model's scale.
     * @type {function}
     * @returns {float}
     * @nodiscard
     */
    function GetModelScale();

    /**
     * Get the current animation's playback rate.
     * @type {function}
     * @returns {float}
     * @nodiscard
     */
    function GetPlaybackRate();

    /**
     * Get the current-playing sequence's ID.
     * @type {function}
     * @returns {integer}
     * @nodiscard
     */
    function GetSequence();

    /**
     * Get the activity name for a sequence by sequence ID.
     * @type {function}
     * @param {integer} id
     * @returns {string}
     * @nodiscard
     */
    function GetSequenceActivityName(id);

    /**
     * Get a sequence duration in seconds by sequence ID.
     * @type {function}
     * @param {integer} id
     * @returns {float}
     * @nodiscard
     */
    function GetSequenceDuration(id);

    /**
     * Get a sequence name by sequence ID.
     * @type {function}
     * @param {integer} id
     * @returns {string}
     * @nodiscard
     */
    function GetSequenceName(id);

    /**
     * Gets the current skin index.
     * @type {function}
     * @returns {integer}
     * @nodiscard
     */
    function GetSkin();

    /**
     * Ask whether the main sequence is done playing.
     * @type {function}
     * @returns {bool}
     * @nodiscard
     */
    function IsSequenceFinished();

    /**
     * Get the named activity index.
     * @type {function}
     * @param {string} activity
     * @returns {integer} `-1` if the activity does not exist.
     * @nodiscard
     */
    function LookupActivity(activity);

    /**
     * Get the named attachment index.
     * @type {function}
     * @param {string} name
     * @returns {integer} `0` if the attachment does not exist.
     * @nodiscard
     */
    function LookupAttachment(name);

    /**
     * Get the named bone index.
     * @type {function}
     * @param {string} bone
     * @returns {integer} `-1` if the bone does not exist.
     * @nodiscard
     */
    function LookupBone(bone);

    /**
     * Gets the pose parameter's index.
     * @type {function}
     * @param {string} name
     * @returns {integer} `-1` if the pose parameter does not exist.
     * @nodiscard
     */
    function LookupPoseParameter(name);

    /**
     * Looks up a sequence by names of sequences or activities.
     * @type {function}
     * @param {string} name
     * @returns {integer} `-1` if not found.
     * @nodiscard
     */
    function LookupSequence(name);

    /**
     * Reset a sequence by sequence ID. If the ID is different, switch to the new sequence.
     * @type {function}
     * @param {integer} id
     */
    function ResetSequence(id);

    /**
     * Set the bodygroup by ID.
     * @type {function}
     * @param {integer} id
     * @param {integer} value
     */
    function SetBodygroup(id, value);

    /**
     * Sets the model's current animation cycle from `0` to `1`.
     *
     * **Note**: Only works if `m_bClientSideAnimation` is set to `false`.
     * @type {function}
     * @param {float} cycle
     */
    function SetCycle(cycle);

    /**
     * Set a model for this entity. Automatically precaches and maintains sequence/cycle if possible.
     * @type {function}
     * @param {string|null} model_name
     */
    function SetModelSimple(model_name);

    /**
     * Changes a model's scale over time. Set `change_duration` to `0.0` to change instantly.
     * @type {function}
     * @param {float} scale
     * @param {float} change_duration
     */
    function SetModelScale(scale, change_duration);

    /**
     * Set the current animation's playback rate.
     * @type {function}
     * @param {float} rate
     */
    function SetPlaybackRate(rate);

    /**
     * Sets a pose parameter value.
     * @type {function}
     * @param {integer} id
     * @param {float} value
     * @returns {float} The effective value after clamping or looping.
     */
    function SetPoseParameter(id, value);

    /**
     * Plays a sequence by sequence ID.
     *
     * **Warning**: Can cause animation stutters. Consider using `ResetSequence` instead.
     * @type {function}
     * @param {integer} id
     */
    function SetSequence(id);

    /**
     * Sets the model's skin.
     * @type {function}
     * @param {integer} index
     */
    function SetSkin(index);

    /**
     * Stop the current animation (same as `SetPlaybackRate(0.0)`).
     * @type {function}
     */
    function StopAnimation();

    /**
     * Advance animation frame to some time in the future with an automatically calculated interval.
     * @type {function}
     */
    function StudioFrameAdvance();

    /**
     * Advance animation frame to some time in the future with a manual interval.
     * @type {function}
     * @param {float} dt
     */
    function StudioFrameAdvanceManual(dt);
}

/**
 * Script handle class for any weapon entities that can be part of a player's inventory.
 * @type {class}
 */
class CBaseCombatWeapon extends CBaseAnimating {
    /**
     * Retrieve the script-side data associated with an entity.
     * @override
     * @type {function}
     * @returns {table|null}
     * @nodiscard
     */
    function GetScriptScope() {
        return {
            /** @type {this} */
            self = null
            /** @type {string} */
            __vname = null
            /** @type {integer} */
            __vrefs = null
        }
    }

    /**
     * Can this weapon be selected.
     * @type {function}
     * @returns {bool}
     * @nodiscard
     */
    function CanBeSelected();

    /**
     * Current ammo in clip1.
     * @type {function}
     * @returns {integer} `-1` if clip1 is not present.
     * @nodiscard
     */
    function Clip1();

    /**
     * Current ammo in clip2.
     * @type {function}
     * @returns {integer} `-1` if clip2 is not present.
     * @nodiscard
     */
    function Clip2();

    /**
     * Default size of clip1.
     * @type {function}
     * @returns {integer} `-1` if clip1 is not present.
     * @nodiscard
     */
    function GetDefaultClip1();

    /**
     * Default size of clip2.
     * @type {function}
     * @returns {integer} `-1` if clip2 is not present.
     * @nodiscard
     */
    function GetDefaultClip2();

    /**
     * Max size of clip1.
     * @type {function}
     * @returns {integer} `-1` if clip1 is not present.
     * @nodiscard
     */
    function GetMaxClip1();

    /**
     * Max size of clip2.
     * @type {function}
     * @returns {integer} `-1` if clip2 is not present.
     * @nodiscard
     */
    function GetMaxClip2();

    /**
     * Gets the weapon's internal name (not the targetname!)
     *
     * **Warning**: Conflicts with `CBaseEntity`'s `GetName`. Use `CBaseEntity.GetName.call(weapon)` for targetname.
     * @override
     * @type {function}
     * @returns {string}
     * @nodiscard
     */
    function GetName();

    /**
     * Gets the weapon's current position.
     * @type {function}
     * @returns {integer}
     * @nodiscard
     */
    function GetPosition();

    /**
     * Current primary ammo count.
     * @type {function}
     * @returns {integer}
     * @nodiscard
     */
    function GetPrimaryAmmoCount();

    /**
     * Returns the primary ammo type.
     * @type {function}
     * @returns {integer}
     * @nodiscard
     */
    function GetPrimaryAmmoType();

    /**
     * Gets the weapon's print name.
     * @type {function}
     * @returns {string}
     * @nodiscard
     */
    function GetPrintName();

    /**
     * Current secondary ammo count.
     * @type {function}
     * @returns {integer}
     * @nodiscard
     */
    function GetSecondaryAmmoCount();

    /**
     * Returns the secondary ammo type.
     * @type {function}
     * @returns {integer}
     * @nodiscard
     */
    function GetSecondaryAmmoType();

    /**
     * Gets the weapon's current slot.
     * @type {function}
     * @returns {integer}
     * @nodiscard
     */
    function GetSlot();

    /**
     * Get the weapon subtype.
     * @type {function}
     * @returns {integer}
     * @nodiscard
     */
    function GetSubType();

    /**
     * Get the weapon flags.
     * @type {function}
     * @returns {integer}
     * @nodiscard
     */
    function GetWeaponFlags();

    /**
     * Get the weapon weighting/importance.
     * @type {function}
     * @returns {integer}
     * @nodiscard
     */
    function GetWeight();

    /**
     * Do we have any ammo?
     * @type {function}
     * @returns {bool}
     * @nodiscard
     */
    function HasAnyAmmo();

    /**
     * Do we have any primary ammo?
     * @type {function}
     * @returns {bool}
     * @nodiscard
     */
    function HasPrimaryAmmo();

    /**
     * Do we have any secondary ammo?
     * @type {function}
     * @returns {bool}
     * @nodiscard
     */
    function HasSecondaryAmmo();

    /**
     * Are we allowed to switch to this weapon?
     * @type {function}
     * @returns {bool}
     * @nodiscard
     */
    function IsAllowedToSwitch();

    /**
     * Returns whether this is a melee weapon.
     * @type {function}
     * @returns {bool}
     * @nodiscard
     */
    function IsMeleeWeapon();

    /**
     * Force a primary attack.
     *
     * **Warning**: Hitscan and melee weapons require lag compensation information to be present.
     * @type {function}
     */
    function PrimaryAttack();

    /**
     * Force a secondary attack.
     *
     * **Warning**: Hitscan and melee weapons require lag compensation information to be present.
     * @type {function}
     */
    function SecondaryAttack();

    /**
     * Set current ammo in clip1.
     * @type {function}
     * @param {integer} amount
     */
    function SetClip1(amount);

    /**
     * Set current ammo in clip2.
     * @type {function}
     * @param {integer} amount
     */
    function SetClip2(amount);

    /**
     * Sets a custom view model for this weapon by model name.
     * @type {function}
     * @param {string|null} model_name
     */
    function SetCustomViewModel(model_name);

    /**
     * Sets a custom view model for this weapon by modelindex.
     * @type {function}
     * @param {integer} model_index
     */
    function SetCustomViewModelModelIndex(model_index);

    /**
     * Set the weapon subtype.
     * @type {function}
     * @param {integer} subtype
     */
    function SetSubType(subtype);

    /**
     * Do we use clips for ammo 1?
     * @type {function}
     * @returns {bool}
     * @nodiscard
     */
    function UsesClipsForAmmo1();

    /**
     * Do we use clips for ammo 2?
     * @type {function}
     * @returns {bool}
     * @nodiscard
     */
    function UsesClipsForAmmo2();

    /**
     * Do we use primary ammo?
     * @type {function}
     * @returns {bool}
     * @nodiscard
     */
    function UsesPrimaryAmmo();

    /**
     * Do we use secondary ammo?
     * @type {function}
     * @returns {bool}
     * @nodiscard
     */
    function UsesSecondaryAmmo();

    /**
     * Is this weapon visible in weapon selection?
     * @type {function}
     * @returns {bool}
     * @nodiscard
     */
    function VisibleInWeaponSelection();
}

/**
 * This is just multiple inheritance of `CBaseCombatWeapon` and `CEconEntity`
 * with no additional methods added. Here it inherits `CBaseCombatWeapon`
 * and copies `CEconEntity` methods to achieve the same result. (Why C++
 * developers are spreading their broken OOP curse on everyone else?)
 * @type {class}
 * @extends {CBaseCombatWeapon|CEconEntity}
 */
class CTFWeaponBase extends CBaseCombatWeapon {
    /**
     * Retrieve the script-side data associated with an entity.
     * @override
     * @type {function}
     * @returns {table|null}
     * @nodiscard
     */
    function GetScriptScope() {
        return {
            /** @type {this} */
            self = null
            /** @type {string} */
            __vname = null
            /** @type {integer} */
            __vrefs = null
        }
    }

    /**
     * Add an attribute to the entity. Set duration to `0` or lower for infinite duration.
     *
     * **Note**: For players use `AddCustomAttribute` instead.
     * @type {function}
     * @param {attribute} name
     * @param {float} value
     * @param {float} duration
     */
    function AddAttribute(name, value, duration);

    /**
     * Get an attribute float from the entity.
     * @type {function}
     * @param {attribute} name
     * @param {float} default_value
     * @returns {float} `default_value` if not found.
     * @nodiscard
     */
    function GetAttribute(name, default_value);

    /**
     * Remove an attribute from the entity.
     *
     * **Note**: Static attributes cannot be removed with this method.
     * @type {function}
     * @param {attribute} name
     */
    function RemoveAttribute(name);

    /**
     * Relinks attributes to provisioners.
     * @type {function}
     */
    function ReapplyProvision();
}

/**
 * Animated characters who have vertex flex capability (e.g., facial expressions).
 * @type {class}
 */
class CBaseFlex extends CBaseAnimating {
    /**
     * Retrieve the script-side data associated with an entity.
     * @override
     * @type {function}
     * @returns {table|null}
     * @nodiscard
     */
    function GetScriptScope() {
        return {
            /** @type {this} */
            self = null
            /** @type {string} */
            __vname = null
            /** @type {integer} */
            __vrefs = null
        }
    }

    /**
     * Play the specified .vcd file, causing the related characters to speak and subtitles to play.
     * @type {function}
     * @param {string} scene_file
     * @param {float} delay
     * @returns {float}
     */
    function PlayScene(scene_file, delay);
}

/**
 * Combat entities with similar movement capabilities to a player.
 * @type {class}
 */
class CBaseCombatCharacter extends CBaseFlex {
    /**
     * Retrieve the script-side data associated with an entity.
     * @override
     * @type {function}
     * @returns {table|null}
     * @nodiscard
     */
    function GetScriptScope() {
        return {
            /** @type {this} */
            self = null
            /** @type {string} */
            __vname = null
            /** @type {integer} */
            __vrefs = null
        }
    }

    /**
     * Return the last nav area occupied, `null` if unknown.
     * @type {function}
     * @returns {CTFNavArea|null}
     * @nodiscard
     */
    function GetLastKnownArea();
}

/**
 * Script handle class for player entities.
 * @type {class}
 */
class CBasePlayer extends CBaseCombatCharacter {
    /**
     * Retrieve the script-side data associated with an entity.
     * @override
     * @type {function}
     * @returns {table|null}
     * @nodiscard
     */
    function GetScriptScope() {
        return {
            /** @type {this} */
            self = null
            /** @type {string} */
            __vname = null
            /** @type {integer} */
            __vrefs = null
        }
    }

    /**
     * Whether the player is being forced by SetForceLocalDraw to be drawn.
     * @type {function}
     * @returns {bool}
     * @nodiscard
     */
    function GetForceLocalDraw();

    /**
     * Get a vector containing max bounds of the player in local space.
     * @type {function}
     * @returns {Vector}
     * @nodiscard
     */
    function GetPlayerMaxs();

    /**
     * Get a vector containing min bounds of the player in local space.
     * @type {function}
     * @returns {Vector}
     * @nodiscard
     */
    function GetPlayerMins();

    /**
     * Gets the current overlay material set by SetScriptOverlayMaterial.
     * @type {function}
     * @returns {string}
     * @nodiscard
     */
    function GetScriptOverlayMaterial();

    /**
     * Returns `true` if the player is in noclip mode.
     * @type {function}
     * @returns {bool}
     * @nodiscard
     */
    function IsNoclipping();

    /**
     * Forces the player to be drawn as if they were in thirdperson.
     * @type {function}
     * @param {bool} toggle
     */
    function SetForceLocalDraw(toggle);

    /**
     * Sets the overlay material that can't be overridden by other overlays.
     * @type {function}
     * @param {string|null} material
     */
    function SetScriptOverlayMaterial(material);

    /**
     * Snap the player's eye angles to this.
     * @type {function}
     * @param {QAngle} angles
     */
    function SnapEyeAngles(angles);

    /**
     * Ow! Punches the player's view.
     * @type {function}
     * @param {QAngle} angle_offset
     */
    function ViewPunch(angle_offset);

    /**
     * Resets the player's view punch if the offset stays below the given tolerance.
     * @type {function}
     * @param {float} tolerance
     */
    function ViewPunchReset(tolerance);
}

/**
 * Script handle class for economic equippables (hats and weapons).
 * @type {class}
 */
class CEconEntity extends CBaseAnimating {
    /**
     * Retrieve the script-side data associated with an entity.
     * @override
     * @type {function}
     * @returns {table|null}
     * @nodiscard
     */
    function GetScriptScope() {
        return {
            /** @type {this} */
            self = null
            /** @type {string} */
            __vname = null
            /** @type {integer} */
            __vrefs = null
        }
    }

    /**
     * Add an attribute to the entity. Set duration to `0` or lower for infinite duration.
     *
     * **Note**: For players use `AddCustomAttribute` instead.
     * @type {function}
     * @param {attribute} name
     * @param {float} value
     * @param {float} duration
     */
    function AddAttribute(name, value, duration);

    /**
     * Get an attribute float from the entity.
     * @type {function}
     * @param {attribute} name
     * @param {float} default_value
     * @returns {float} `default_value` if not found.
     * @nodiscard
     */
    function GetAttribute(name, default_value);

    /**
     * Remove an attribute from the entity.
     *
     * **Note**: Static attributes cannot be removed with this method.
     * @type {function}
     * @param {attribute} name
     */
    function RemoveAttribute(name);

    /**
     * Relinks attributes to provisioners.
     * @type {function}
     */
    function ReapplyProvision();
}

/**
 * Script handle class for player entities of Team Fortress 2.
 * @type {class}
 */
class CTFPlayer extends CBasePlayer {
    /**
     * Retrieve the script-side data associated with an entity.
     * @override
     * @type {function}
     * @nodiscard
     * @returns {table|null}
     */
    function GetScriptScope() {
        return {
            /** @type {this} */
            self = null
            /** @type {string} */
            __vname = null
            /** @type {integer} */
            __vrefs = null
        }
    }

    /**
     * @type {function}
     * @param {integer} cond See [Constants.ETFCond](https://developer.valvesoftware.com/wiki/Team_Fortress_2/Scripting/Script_Functions/Constants#ETFCond)
     */
    function AddCond(cond);

    /**
     * @type {function}
     * @param {integer} cond See [Constants.ETFCond](https://developer.valvesoftware.com/wiki/Team_Fortress_2/Scripting/Script_Functions/Constants#ETFCond)
     * @param {float} duration
     * @param {CBaseEntity|null} provider
     */
    function AddCondEx(cond, duration, provider);

    /**
     * Give the player some cash for MvM. New value is bounded between 0-30000.
     * @type {function}
     * @param {integer} amount
     */
    function AddCurrency(amount);

    /**
     * Add a custom attribute to the player. Set duration to `0` or lower for infinite.
     *
     * **Note**: Does not work when applied in the `player_spawn` event.
     * @type {function}
     * @param {attribute} name
     * @param {float} value
     * @param {float} duration
     */
    function AddCustomAttribute(name, value, duration);

    /**
     * Hides a HUD element(s).
     * @type {function}
     * @param {integer} flags See [Constants.FHideHUD](https://developer.valvesoftware.com/wiki/Team_Fortress_2/Scripting/Script_Functions/Constants#FHideHUD)
     */
    function AddHudHideFlags(flags);

    /**
     * Apply a view punch along the pitch angle.
     * @type {function}
     * @param {float} impulse
     * @returns {bool} `true` if the punch was applied.
     */
    function ApplyPunchImpulseX(impulse);

    /**
     * Make a player bleed for a set duration of time.
     * @type {function}
     * @param {float} duration
     */
    function BleedPlayer(duration);

    /**
     * Make a player bleed with specific damage per tick and custom damage type.
     * @type {function}
     * @param {float} duration
     * @param {integer} damage
     * @param {bool} endless
     * @param {integer} custom_damage_type See [Constants.ETFDmgCustom](https://developer.valvesoftware.com/wiki/Team_Fortress_2/Scripting/Script_Functions/Constants#ETFDmgCustom)
     */
    function BleedPlayerEx(duration, damage, endless, custom_damage_type);

    /**
     * Cancels any taunt in progress.
     * @type {function}
     */
    function CancelTaunt();

    /**
     * Can the player air dash/double jump?
     * @type {function}
     * @returns {bool}
     * @nodiscard
     */
    function CanAirDash();

    /**
     * @type {function}
     * @returns {bool}
     * @nodiscard
     */
    function CanBeDebuffed();

    /**
     * @type {function}
     * @returns {bool}
     * @nodiscard
     */
    function CanBreatheUnderwater();

    /**
     * Can the player duck?
     * @type {function}
     * @returns {bool}
     * @nodiscard
     */
    function CanDuck();

    /**
     * Can the player get wet by jarate/milk?
     * @type {function}
     * @returns {bool}
     * @nodiscard
     */
    function CanGetWet();

    /**
     * Can the player jump?
     * @type {function}
     * @returns {bool}
     * @nodiscard
     */
    function CanJump();

    /**
     * Can the player move?
     * @type {function}
     * @returns {bool}
     * @nodiscard
     */
    function CanPlayerMove();

    /**
     * @type {function}
     */
    function ClearCustomModelRotation();

    /**
     * @type {function}
     */
    function ClearSpells();

    /**
     * Stops active taunt from damaging or cancels Rock-Paper-Scissors result.
     * @type {function}
     */
    function ClearTauntAttack();

    /**
     * Performs taunts attacks if available.
     * @type {function}
     */
    function DoTauntAttack();

    /**
     * Force player to drop the flag (intelligence).
     * @type {function}
     * @param {bool} silent
     */
    function DropFlag(silent);

    /**
     * Force player to drop the rune.
     * @type {function}
     * @param {bool} apply_force
     * @param {integer} team See [Constants.ETFTeam](https://developer.valvesoftware.com/wiki/Team_Fortress_2/Scripting/Script_Functions/Constants#ETFTeam)
     */
    function DropRune(apply_force, team);

    /**
     * Stops a looping taunt (obeys minimum time rules).
     * @type {function}
     */
    function EndLongTaunt();

    /**
     * Equips a wearable on the viewmodel.
     * @type {function}
     * @param {CBaseEntity} entity
     */
    function EquipWearableViewModel(entity);

    /**
     * @type {function}
     */
    function ExtinguishPlayerBurning();

    /**
     * Makes e.g. a heavy go AAAAAAAAAaAaa like they are firing their minigun.
     * @type {function}
     */
    function FiringTalk();

    /**
     * Force player to change their team.
     * @type {function}
     * @param {integer} team See [Constants.ETFTeam](https://developer.valvesoftware.com/wiki/Team_Fortress_2/Scripting/Script_Functions/Constants#ETFTeam)
     * @param {bool} full_team_switch
     */
    function ForceChangeTeam(team, full_team_switch);

    /**
     * Force regenerates and respawns the player.
     * @type {function}
     */
    function ForceRegenerateAndRespawn();

    /**
     * Force respawns the player.
     * @type {function}
     */
    function ForceRespawn();

    /**
     * Get the player's current weapon.
     * @type {function}
     * @returns {CTFWeaponBase|null}
     * @nodiscard
     */
    function GetActiveWeapon();

    /**
     * @type {function}
     * @returns {integer}
     * @nodiscard
     */
    function GetBackstabs();

    /**
     * @type {function}
     * @returns {integer}
     * @nodiscard
     */
    function GetBonusPoints();

    /**
     * @type {function}
     * @returns {integer}
     * @nodiscard
     */
    function GetBotType();

    /**
     * @type {function}
     * @returns {integer}
     * @nodiscard
     */
    function GetBuildingsDestroyed();

    /**
     * @type {function}
     * @returns {integer}
     * @nodiscard
     */
    function GetCaptures();

    /**
     * Gets the eye height of the player.
     * @type {function}
     * @returns {Vector}
     * @nodiscard
     */
    function GetClassEyeHeight();

    /**
     * Returns duration of the condition.
     * @type {function}
     * @param {integer} cond See [Constants.ETFCond](https://developer.valvesoftware.com/wiki/Team_Fortress_2/Scripting/Script_Functions/Constants#ETFCond)
     * @returns {float} `0` if not applied; `-1` if infinite.
     * @nodiscard
     */
    function GetCondDuration(cond);

    /**
     * Get an attribute float from the player.
     * @type {function}
     * @param {attribute} name
     * @param {float} default_value
     * @returns {float} `default_value` if not found.
     * @nodiscard
     */
    function GetCustomAttribute(name, default_value);

    /**
     * Get player's cash for MvM.
     * @type {function}
     * @returns {integer}
     * @nodiscard
     */
    function GetCurrency();

    /**
     * @type {function}
     * @returns {float}
     * @nodiscard
     */
    function GetCurrentTauntMoveSpeed();

    /**
     * @type {function}
     * @returns {integer}
     * @nodiscard
     */
    function GetDefenses();

    /**
     * @type {function}
     * @returns {integer}
     * @nodiscard
     */
    function GetDisguiseAmmoCount();

    /**
     * @type {function}
     * @returns {CTFPlayer|null}
     * @nodiscard
     */
    function GetDisguiseTarget();

    /**
     * @type {function}
     * @returns {integer}
     * @nodiscard
     */
    function GetDisguiseTeam();

    /**
     * @type {function}
     * @returns {integer}
     * @nodiscard
     */
    function GetDominations();

    /**
     * What entity is the player grappling?
     * @type {function}
     * @returns {CBaseEntity|null}
     * @nodiscard
     */
    function GetGrapplingHookTarget();

    /**
     * @type {function}
     * @returns {integer}
     * @nodiscard
     */
    function GetHeadshots();

    /**
     * @type {function}
     * @returns {integer}
     * @nodiscard
     */
    function GetHealPoints();

    /**
     * Who is the medic healing?
     * @type {function}
     * @returns {CBaseEntity|null}
     * @nodiscard
     */
    function GetHealTarget();

    /**
     * Gets current hidden HUD elements.
     * @type {function}
     * @returns {integer} See [Constants.FHideHUD](https://developer.valvesoftware.com/wiki/Team_Fortress_2/Scripting/Script_Functions/Constants#FHideHUD)
     * @nodiscard
     */
    function GetHudHideFlags();

    /**
     * @type {function}
     * @returns {integer}
     * @nodiscard
     */
    function GetInvulns();

    /**
     * @type {function}
     * @returns {integer}
     * @nodiscard
     */
    function GetKillAssists();

    /**
     * @type {function}
     * @returns {CTFWeaponBase|null}
     * @nodiscard
     */
    function GetLastWeapon();

    /**
     * Get next change class time.
     * @type {function}
     * @returns {float}
     * @nodiscard
     */
    function GetNextChangeClassTime();

    /**
     * Get next change team time.
     * @type {function}
     * @returns {float}
     * @nodiscard
     */
    function GetNextChangeTeamTime();

    /**
     * Get next health regen time.
     * @type {function}
     * @returns {float}
     * @nodiscard
     */
    function GetNextRegenTime();

    /**
     * @type {function}
     * @returns {integer}
     * @nodiscard
     */
    function GetPlayerClass();

    /**
     * @type {function}
     * @returns {float}
     * @nodiscard
     */
    function GetRageMeter();

    /**
     * @type {function}
     * @returns {integer}
     * @nodiscard
     */
    function GetResupplyPoints();

    /**
     * @type {function}
     * @returns {integer}
     * @nodiscard
     */
    function GetRevenge();

    /**
     * @type {function}
     * @returns {float}
     * @nodiscard
     */
    function GetScoutHypeMeter();

    /**
     * @type {function}
     * @returns {float}
     * @nodiscard
     */
    function GetSpyCloakMeter();

    /**
     * @type {function}
     * @returns {integer}
     * @nodiscard
     */
    function GetTeleports();

    /**
     * Timestamp until a taunt attack lasts. `0` if unavailable.
     * @type {function}
     * @returns {float}
     * @nodiscard
     */
    function GetTauntAttackTime();

    /**
     * Timestamp until taunt is stopped.
     * @type {function}
     * @returns {float}
     * @nodiscard
     */
    function GetTauntRemoveTime();

    /**
     * Timestamp when kart was reversed. `FLT_MAX` if yet to be done.
     * @type {function}
     * @returns {float}
     * @nodiscard
     */
    function GetVehicleReverseTime();

    /**
     * When did the player last call medic. `99999.9` if yet to be done.
     * @type {function}
     * @returns {float}
     * @nodiscard
     */
    function GetTimeSinceCalledForMedic();

    /**
     * @type {function}
     * @param {bool} remove
     * @param {bool} refund
     * @nodiscard
     */
    function GrantOrRemoveAllUpgrades(remove, refund);

    /**
     * Currently holding an item (e.g. capture flag)?
     * @type {function}
     * @returns {bool}
     * @nodiscard
     */
    function HasItem();

    /**
     * Spoofs a taunt command from the player.
     * @type {function}
     * @param {integer} taunt_slot
     */
    function HandleTauntCommand(taunt_slot);

    /**
     * @type {function}
     * @returns {bool}
     * @nodiscard
     */
    function InAirDueToExplosion();

    /**
     * @type {function}
     * @returns {bool}
     * @nodiscard
     */
    function InAirDueToKnockback();

    /**
     * @type {function}
     * @param {integer} cond See [Constants.ETFCond](https://developer.valvesoftware.com/wiki/Team_Fortress_2/Scripting/Script_Functions/Constants#ETFCond)
     * @returns {bool}
     * @nodiscard
     */
    function InCond(cond);

    /**
     * @type {function}
     * @returns {bool}
     * @nodiscard
     */
    function IsAirDashing();

    /**
     * Returns `true` if the taunt will be stopped.
     * @type {function}
     * @returns {bool}
     * @nodiscard
     */
    function IsAllowedToRemoveTaunt();

    /**
     * @type {function}
     * @returns {bool}
     * @nodiscard
     */
    function IsAllowedToTaunt();

    /**
     * Returns `true` if the player matches this bot type.
     * @type {function}
     * @param {integer} type See [Constants.EBotType](https://developer.valvesoftware.com/wiki/Team_Fortress_2/Scripting/Script_Functions/Constants#EBotType)
     * @returns {bool}
     * @nodiscard
     */
    function IsBotOfType(type);

    /**
     * Is this player calling for medic?
     * @type {function}
     * @returns {bool}
     * @nodiscard
     */
    function IsCallingForMedic();

    /**
     * @type {function}
     * @returns {bool}
     * @nodiscard
     */
    function IsCarryingRune();

    /**
     * @type {function}
     * @returns {bool}
     * @nodiscard
     */
    function IsControlStunned();

    /**
     * @type {function}
     * @returns {bool}
     * @nodiscard
     */
    function IsCritBoosted();

    /**
     * Returns `true` if the player is a puppet or AI bot.
     * @type {function}
     * @returns {bool}
     * @nodiscard
     */
    function IsFakeClient();

    /**
     * @type {function}
     * @returns {bool}
     * @nodiscard
     */
    function IsFireproof();

    /**
     * @type {function}
     * @returns {bool}
     * @nodiscard
     */
    function IsFullyInvisible();

    /**
     * @type {function}
     * @returns {bool}
     * @nodiscard
     */
    function IsHypeBuffed();

    /**
     * @type {function}
     * @returns {bool}
     * @nodiscard
     */
    function IsImmuneToPushback();

    /**
     * @type {function}
     * @returns {bool}
     * @nodiscard
     */
    function IsInspecting();

    /**
     * @type {function}
     * @returns {bool}
     * @nodiscard
     */
    function IsInvulnerable();

    /**
     * @type {function}
     * @returns {bool}
     * @nodiscard
     */
    function IsJumping();

    /**
     * Is this player an MvM mini-boss?
     * @type {function}
     * @returns {bool}
     * @nodiscard
     */
    function IsMiniBoss();

    /**
     * @type {function}
     * @returns {bool}
     * @nodiscard
     */
    function IsParachuteEquipped();

    /**
     * Returns `true` if we placed a sapper in the last few moments.
     * @type {function}
     * @returns {bool}
     * @nodiscard
     */
    function IsPlacingSapper();

    /**
     * @type {function}
     * @returns {bool}
     * @nodiscard
     */
    function IsRageDraining();

    /**
     * @type {function}
     * @returns {bool}
     * @nodiscard
     */
    function IsRegenerating();

    /**
     * Returns `true` if we are currently sapping.
     * @type {function}
     * @returns {bool}
     * @nodiscard
     */
    function IsSapping();

    /**
     * @type {function}
     * @returns {bool}
     * @nodiscard
     */
    function IsSnared();

    /**
     * @type {function}
     * @returns {bool}
     * @nodiscard
     */
    function IsStealthed();

    /**
     * @type {function}
     * @returns {bool}
     * @nodiscard
     */
    function IsTaunting();

    /**
     * @type {function}
     * @returns {bool}
     * @nodiscard
     */
    function IsUsingActionSlot();

    /**
     * @type {function}
     * @returns {bool}
     * @nodiscard
     */
    function IsViewingCYOAPDA();

    /**
     * Resupplies a player. If `refill_health_ammo` is set, clears negative conds and gives health/ammo.
     * @type {function}
     * @param {bool} refill_health_ammo
     */
    function Regenerate(refill_health_ammo);

    /**
     * Remove all conditions.
     * @type {function}
     */
    function RemoveAllCond();

    /**
     * **Bug**: This does not actually remove all items.
     * It only drops the passtime ball, intelligence, disables radius healing, and hides the Spy invis watch.
     * @type {function}
     * @param {bool} unused
     */
    function RemoveAllItems(unused);

    /**
     * Remove all player objects (e.g. dispensers/sentries).
     * @type {function}
     * @param {bool} explode
     */
    function RemoveAllObjects(explode);

    /**
     * Removes a condition.
     * @type {function}
     * @param {integer} cond See [Constants.ETFCond](https://developer.valvesoftware.com/wiki/Team_Fortress_2/Scripting/Script_Functions/Constants#ETFCond)
     */
    function RemoveCond(cond);

    /**
     * Extended version of `RemoveCond`. Allows forcefully removing the condition.
     * @type {function}
     * @param {integer} cond See [Constants.ETFCond](https://developer.valvesoftware.com/wiki/Team_Fortress_2/Scripting/Script_Functions/Constants#ETFCond)
     * @param {bool} ignore_duration
     */
    function RemoveCondEx(cond, ignore_duration);

    /**
     * Take away money from a player. Lower bounded to `0`.
     * @type {function}
     * @param {integer} amount
     */
    function RemoveCurrency(amount);

    /**
     * Remove a custom attribute from the player.
     * @type {function}
     * @param {attribute} name
     */
    function RemoveCustomAttribute(name);

    /**
     * Undisguise a spy.
     * @type {function}
     */
    function RemoveDisguise();

    /**
     * Unhides a HUD element(s).
     * @type {function}
     * @param {integer} flags See [Constants.FHideHUD](https://developer.valvesoftware.com/wiki/Team_Fortress_2/Scripting/Script_Functions/Constants#FHideHUD)
     */
    function RemoveHudHideFlags(flags);

    /**
     * Un-invisible a spy.
     * @type {function}
     */
    function RemoveInvisibility();

    /**
     * @type {function}
     */
    function RemoveTeleportEffect();

    /**
     * @type {function}
     */
    function ResetScores();

    /**
     * @type {function}
     */
    function RollRareSpell();

    /**
     * @type {function}
     * @param {integer} cond See [Constants.ETFCond](https://developer.valvesoftware.com/wiki/Team_Fortress_2/Scripting/Script_Functions/Constants#ETFCond)
     * @param {float} duration
     */
    function SetCondDuration(cond, duration);

    /**
     * Set player's cash for MvM. Does not have any bounds checking.
     * @type {function}
     * @param {integer} amount
     */
    function SetCurrency(amount);

    /**
     * @type {function}
     * @param {float} speed
     */
    function SetCurrentTauntMoveSpeed(speed);

    /**
     * Sets a custom player model without animations (model will T-pose).
     * @type {function}
     * @param {string|null} model_name
     */
    function SetCustomModel(model_name);

    /**
     * @type {function}
     * @param {Vector} offset
     */
    function SetCustomModelOffset(offset);

    /**
     * @type {function}
     * @param {bool} toggle
     */
    function SetCustomModelRotates(toggle);

    /**
     * @type {function}
     * @param {QAngle} angles
     */
    function SetCustomModelRotation(angles);

    /**
     * @type {function}
     * @param {bool} toggle
     */
    function SetCustomModelVisibleToSelf(toggle);

    /**
     * Sets a custom player model with full animations.
     * @type {function}
     * @param {string|null} model_name
     */
    function SetCustomModelWithClassAnimations(model_name);

    /**
     * @type {function}
     * @param {integer} count
     */
    function SetDisguiseAmmoCount(count);

    /**
     * @type {function}
     * @param {integer} toggle
     */
    function SetForcedTauntCam(toggle);

    /**
     * Set the player's target grapple entity.
     * @type {function}
     * @param {CBaseEntity|null} entity
     * @param {bool} bleed
     */
    function SetGrapplingHookTarget(entity, bleed);

    /**
     * Force HUD hide flags to a value.
     * @type {function}
     * @param {integer} flags See [Constants.FHideHUD](https://developer.valvesoftware.com/wiki/Team_Fortress_2/Scripting/Script_Functions/Constants#FHideHUD)
     */
    function SetHudHideFlags(flags);

    /**
     * Make this player an MvM mini-boss.
     * @type {function}
     * @param {bool} toggle
     */
    function SetIsMiniBoss(toggle);

    /**
     * Set next change class time.
     * @type {function}
     * @param {float} time
     */
    function SetNextChangeClassTime(time);

    /**
     * Set next change team time.
     * @type {function}
     * @param {float} time
     */
    function SetNextChangeTeamTime(time);

    /**
     * Set next available resupply time.
     * @type {function}
     * @param {float} time
     */
    function SetNextRegenTime(time);

    /**
     * Sets the player class. Updates the player's visuals and model.
     * @type {function}
     * @param {integer} class_index See [Constants.ETFClass](https://developer.valvesoftware.com/wiki/Team_Fortress_2/Scripting/Script_Functions/Constants#ETFClass)
     */
    function SetPlayerClass(class_index);

    /**
     * Sets rage meter from 0 - 100.
     * @type {function}
     * @param {float} percent
     */
    function SetRageMeter(percent);

    /**
     * Rig the result of Rock-Paper-Scissors.
     * @type {function}
     * @param {integer} result (`0`=rock, `1`=paper, `2`=scissors)
     */
    function SetRPSResult(result);

    /**
     * Sets hype meter from 0 - 100.
     * @type {function}
     * @param {float} percent
     */
    function SetScoutHypeMeter(percent);

    /**
     * Sets cloakmeter from 0 - 100.
     * @type {function}
     * @param {float} percent
     */
    function SetSpyCloakMeter(percent);

    /**
     * Set the timestamp when kart was reversed.
     * @type {function}
     * @param {float} time
     */
    function SetVehicleReverseTime(time);

    /**
     * @type {function}
     * @param {bool} toggle
     */
    function SetUseBossHealthBar(toggle);

    /**
     * Stops current taunt.
     * @type {function}
     * @param {bool} remove_prop
     */
    function StopTaunt(remove_prop);

    /**
     * Stuns the player for a specified duration.
     * @type {function}
     * @param {float} duration
     * @param {float} move_speed_reduction
     * @param {integer} flags See [Constants.TF_STUN](https://developer.valvesoftware.com/wiki/Team_Fortress_2/Scripting/Script_Functions/Constants#TF_STUN)
     * @param {CBaseEntity|null} attacker
     */
    function StunPlayer(duration, move_speed_reduction, flags, attacker);

    /**
     * Performs a taunt if allowed.
     * @type {function}
     * @param {integer} taunt_index See [Constants.FTaunts](https://developer.valvesoftware.com/wiki/Team_Fortress_2/Scripting/Script_Functions/Constants#FTaunts)
     * @param {integer} taunt_concept See [Constants.MP_CONCEPT](https://developer.valvesoftware.com/wiki/Team_Fortress_2/Scripting/Script_Functions/Constants#MP_CONCEPT)
     */
    function Taunt(taunt_index, taunt_concept);

    /**
     * Make the player attempt to pick up a building in front of them.
     * @type {function}
     * @returns {bool}
     */
    function TryToPickupBuilding();

    /**
     * @type {function}
     * @param {integer} skin
     */
    function UpdateSkin(skin);

    /**
     * @type {function}
     * @param {integer} cond See [Constants.ETFCond](https://developer.valvesoftware.com/wiki/Team_Fortress_2/Scripting/Script_Functions/Constants#ETFCond)
     * @returns {bool}
     * @nodiscard
     */
    function WasInCond(cond);

    /**
     * @type {function}
     * @param {CTFWeaponBase} weapon
     * @returns {bool}
     * @nodiscard
     */
    function Weapon_CanUse(weapon);

    /**
     * Equips a weapon in the player. Places it inside the `m_hMyWeapons` array.
     * @type {function}
     * @param {CTFWeaponBase} weapon
     */
    function Weapon_Equip(weapon);

    /**
     * @type {function}
     * @param {CTFWeaponBase} weapon
     */
    function Weapon_SetLast(weapon);

    /**
     * The same as calling `EyePosition`.
     * @type {function}
     * @returns {Vector}
     * @nodiscard
     */
    function Weapon_ShootPosition();

    /**
     * Attempts a switch to the given weapon, if present in the player's inventory.
     * @type {function}
     * @param {CTFWeaponBase} weapon
     */
    function Weapon_Switch(weapon);
}

/**
 * Script handle class for bot-controlled players (tf_bot).
 *
 * **Note**: Puppet bots do NOT inherit from this class.
 * @type {class}
 * @extends {CTFPlayer | NextBotCombatCharacter}
 */
class CTFBot extends CTFPlayer {
    /**
     * Retrieve the script-side data associated with an entity.
     * @override
     * @type {function}
     * @returns {table|null}
     * @nodiscard
     */
    function GetScriptScope() {
        return {
            /** @type {this} */
            self = null
            /** @type {string} */
            __vname = null
            /** @type {integer} */
            __vrefs = null
        }
    }

    /**
     * Sets attribute flags on this TFBot.
     * @type {function}
     * @param {integer} attribute See [Constants.FTFBotAttributeType](https://developer.valvesoftware.com/wiki/Team_Fortress_2/Scripting/Script_Functions/Constants#FTFBotAttributeType)
     */
    function AddBotAttribute(attribute);

    /**
     * Adds a bot tag.
     * @type {function}
     * @param {string} tag
     */
    function AddBotTag(tag);

    /**
     * Adds weapon restriction flags.
     * @type {function}
     * @param {integer} flags See [Constants.TFBotWeaponRestrictionType](https://developer.valvesoftware.com/wiki/Team_Fortress_2/Scripting/Script_Functions/Constants#TFBotWeaponRestrictionType)
     */
    function AddWeaponRestriction(flags);

    /**
     * Clears all attribute flags on this TFBot.
     * @type {function}
     */
    function ClearAllBotAttributes();

    /**
     * Clears bot tags.
     * @type {function}
     */
    function ClearAllBotTags();

    /**
     * Removes all weapon restriction flags.
     * @type {function}
     */
    function ClearAllWeaponRestrictions();

    /**
     * Clear current focus.
     * @type {function}
     */
    function ClearAttentionFocus();

    /**
     * Clear the given behavior flag(s) for this bot.
     * @type {function}
     * @param {integer} flags See [Constants.TFBOT_BEHAVIOR](https://developer.valvesoftware.com/wiki/Team_Fortress_2/Scripting/Script_Functions/Constants#TFBOT_BEHAVIOR)
     */
    function ClearBehaviorFlag(flags);

    /**
     * Notice the threat after a delay in seconds.
     * @type {function}
     * @param {CBaseEntity} threat
     * @param {float} delay
     */
    function DelayedThreatNotice(threat, delay);

    /**
     * Forces the current squad to be entirely disbanded by everyone.
     * @type {function}
     */
    function DisbandCurrentSquad();

    /**
     * Get the nav area of the closest vantage point (within distance).
     * @type {function}
     * @param {float} max_distance
     * @returns {CTFNavArea|null}
     */
    function FindVantagePoint(max_distance);

    /**
     * Give me an item!
     * @type {function}
     * @param {string} item_name
     */
    function GenerateAndWearItem(item_name);

    /**
     * Get the given action point for this bot.
     * @type {function}
     * @returns {CBaseEntity|null}
     * @nodiscard
     */
    function GetActionPoint();

    /**
     * Get all bot tags. The key is the index, and the value is the tag.
     * @type {function}
     * @param {table} result
     */
    function GetAllBotTags(result);

    /**
     * Gets the home nav area of the bot.
     * @type {function}
     * @returns {CTFNavArea|null}
     */
    function GetHomeArea();

    /**
     * Returns the bot's difficulty level.
     * @type {function}
     * @returns {integer} See [Constants.ETFBotDifficultyType](https://developer.valvesoftware.com/wiki/Team_Fortress_2/Scripting/Script_Functions/Constants#ETFBotDifficultyType)
     * @nodiscard
     */
    function GetDifficulty();

    /**
     * Gets the max vision range override for the bot.
     * @type {function}
     * @returns {float}
     * @nodiscard
     */
    function GetMaxVisionRangeOverride();

    /**
     * Get this bot's current mission.
     * @type {function}
     * @returns {integer} See [Constants.ETFBotMissionType](https://developer.valvesoftware.com/wiki/Team_Fortress_2/Scripting/Script_Functions/Constants#ETFBotMissionType)
     * @nodiscard
     */
    function GetMission();

    /**
     * Get this bot's current mission target.
     * @type {function}
     * @returns {CBaseEntity|null}
     * @nodiscard
     */
    function GetMissionTarget();

    /**
     * Gets the nearest known sappable target.
     * @type {function}
     * @returns {CBaseEntity|null}
     * @nodiscard
     */
    function GetNearestKnownSappableTarget();

    /**
     * Get this bot's previous mission.
     * @type {function}
     * @returns {integer} See [Constants.ETFBotMissionType](https://developer.valvesoftware.com/wiki/Team_Fortress_2/Scripting/Script_Functions/Constants#ETFBotMissionType)
     * @nodiscard
     */
    function GetPrevMission();

    /**
     * Return the nav area of where we spawned.
     * @type {function}
     * @returns {CTFNavArea|null}
     * @nodiscard
     */
    function GetSpawnArea();

    /**
     * Gets our formation error coefficient.
     * @type {function}
     * @returns {float}
     * @nodiscard
     */
    function GetSquadFormationError();

    /**
     * Checks if this TFBot has the given attributes.
     * @type {function}
     * @param {integer} attribute See [Constants.FTFBotAttributeType](https://developer.valvesoftware.com/wiki/Team_Fortress_2/Scripting/Script_Functions/Constants#FTFBotAttributeType)
     * @returns {bool}
     * @nodiscard
     */
    function HasBotAttribute(attribute);

    /**
     * Checks if this TFBot has the given bot tag.
     * @type {function}
     * @param {string} tag
     * @returns {bool}
     * @nodiscard
     */
    function HasBotTag(tag);

    /**
     * Return `true` if the given mission is this bot's current mission.
     * @type {function}
     * @param {integer} mission See [Constants.ETFBotMissionType](https://developer.valvesoftware.com/wiki/Team_Fortress_2/Scripting/Script_Functions/Constants#ETFBotMissionType)
     * @returns {bool}
     * @nodiscard
     */
    function HasMission(mission);

    /**
     * Checks if this TFBot has the given weapon restriction flags.
     * @type {function}
     * @param {integer} flags See [Constants.TFBotWeaponRestrictionType](https://developer.valvesoftware.com/wiki/Team_Fortress_2/Scripting/Script_Functions/Constants#TFBotWeaponRestrictionType)
     * @returns {bool}
     * @nodiscard
     */
    function HasWeaponRestriction(flags);

    /**
     * @type {function}
     * @returns {bool}
     * @nodiscard
     */
    function IsAmmoFull();

    /**
     * @type {function}
     * @returns {bool}
     * @nodiscard
     */
    function IsAmmoLow();

    /**
     * Is our attention focused right now?
     * @type {function}
     * @returns {bool}
     * @nodiscard
     */
    function IsAttentionFocused();

    /**
     * Is our attention focused on this entity.
     * @type {function}
     * @param {CBaseEntity} entity
     * @returns {bool}
     * @nodiscard
     */
    function IsAttentionFocusedOn(entity);

    /**
     * Return `true` if the given behavior flag(s) are set for this bot.
     * @type {function}
     * @param {integer} flags See [Constants.TFBOT_BEHAVIOR](https://developer.valvesoftware.com/wiki/Team_Fortress_2/Scripting/Script_Functions/Constants#TFBOT_BEHAVIOR)
     * @returns {bool}
     * @nodiscard
     */
    function IsBehaviorFlagSet(flags);

    /**
     * Returns `true`/`false` if the bot's difficulty level matches.
     * @type {function}
     * @param {integer} difficulty See [Constants.ETFBotDifficultyType](https://developer.valvesoftware.com/wiki/Team_Fortress_2/Scripting/Script_Functions/Constants#ETFBotDifficultyType)
     * @returns {bool}
     * @nodiscard
     */
    function IsDifficulty(difficulty);

    /**
     * Checks if we are in a squad.
     * @type {function}
     * @returns {bool}
     * @nodiscard
     */
    function IsInASquad();

    /**
     * Return `true` if this bot has a current mission.
     * @type {function}
     * @returns {bool}
     * @nodiscard
     */
    function IsOnAnyMission();

    /**
     * Checks if the given weapon is restricted for use on the bot.
     * @type {function}
     * @param {CBaseEntity} weapon
     * @returns {bool}
     * @nodiscard
     */
    function IsWeaponRestricted(weapon);

    /**
     * Makes us leave the current squad (if any).
     * @type {function}
     * @nodiscard
     */
    function LeaveSquad();

    /**
     * @type {function}
     * @param {float} duration Defaults to `-1.0`
     */
    function PressAltFireButton(duration = -1.0);

    /**
     * @type {function}
     * @param {float} duration Defaults to `-1.0`
     */
    function PressFireButton(duration = -1.0);

    /**
     * @type {function}
     * @param {float} duration Defaults to `-1.0`
     */
    function PressSpecialFireButton(duration = -1.0);

    /**
     * Removes attribute flags on this TFBot.
     * @type {function}
     * @param {integer} attribute See [Constants.FTFBotAttributeType](https://developer.valvesoftware.com/wiki/Team_Fortress_2/Scripting/Script_Functions/Constants#FTFBotAttributeType)
     */
    function RemoveBotAttribute(attribute);

    /**
     * Removes a bot tag.
     * @type {function}
     * @param {string} tag
     */
    function RemoveBotTag(tag);

    /**
     * Removes weapon restriction flags.
     * @type {function}
     * @param {integer} flags See [Constants.TFBotWeaponRestrictionType](https://developer.valvesoftware.com/wiki/Team_Fortress_2/Scripting/Script_Functions/Constants#TFBotWeaponRestrictionType)
     */
    function RemoveWeaponRestriction(flags);

    /**
     * Set the given action point for this bot.
     * @type {function}
     * @param {CBaseEntity|null} entity
     */
    function SetActionPoint(entity);

    /**
     * Sets our current attention focus to this entity.
     * @type {function}
     * @param {CBaseEntity|null} entity
     */
    function SetAttentionFocus(entity);

    /**
     * Sets if the bot should automatically jump, and how often.
     * @type {function}
     * @param {float} min_time
     * @param {float} max_time
     */
    function SetAutoJump(min_time, max_time);

    /**
     * Set the given behavior flag(s) for this bot.
     * @type {function}
     * @param {integer} flags See [Constants.TFBOT_BEHAVIOR](https://developer.valvesoftware.com/wiki/Team_Fortress_2/Scripting/Script_Functions/Constants#TFBOT_BEHAVIOR)
     */
    function SetBehaviorFlag(flags);

    /**
     * Sets the bots difficulty level.
     * @type {function}
     * @param {integer} difficulty See [Constants.ETFBotDifficultyType](https://developer.valvesoftware.com/wiki/Team_Fortress_2/Scripting/Script_Functions/Constants#ETFBotDifficultyType)
     */
    function SetDifficulty(difficulty);

    /**
     * Set the home nav area of the bot.
     * @type {function}
     * @param {CTFNavArea|null} area
     */
    function SetHomeArea(area);

    /**
     * Sets max vision range override for the bot.
     * @type {function}
     * @param {float} range
     */
    function SetMaxVisionRangeOverride(range);

    /**
     * Set this bot's current mission to the given mission.
     * @type {function}
     * @param {integer} mission See [Constants.ETFBotMissionType](https://developer.valvesoftware.com/wiki/Team_Fortress_2/Scripting/Script_Functions/Constants#ETFBotMissionType)
     * @param {bool} reset_behavior
     */
    function SetMission(mission, reset_behavior);

    /**
     * Set this bot's mission target to the given entity.
     * @type {function}
     * @param {CBaseEntity|null} entity
     */
    function SetMissionTarget(entity);

    /**
     * Set this bot's previous mission to the given mission.
     * @type {function}
     * @param {integer} mission See [Constants.ETFBotMissionType](https://developer.valvesoftware.com/wiki/Team_Fortress_2/Scripting/Script_Functions/Constants#ETFBotMissionType)
     */
    function SetPrevMission(mission);

    /**
     * Sets the scale override for the bot.
     * @type {function}
     * @param {float} scale
     */
    function SetScaleOverride(scale);

    /**
     * Sets if the bot should build instantly.
     * @type {function}
     * @param {bool} toggle
     */
    function SetShouldQuickBuild(toggle);

    /**
     * Sets our formation error coefficient.
     * @type {function}
     * @param {float} coefficient
     */
    function SetSquadFormationError(coefficient);

    /**
     * Returns if the bot should automatically jump.
     * @type {function}
     * @returns {bool}
     * @nodiscard
     */
    function ShouldAutoJump();

    /**
     * Returns if the bot should build instantly.
     * @type {function}
     * @returns {bool}
     * @nodiscard
     */
    function ShouldQuickBuild();

    /**
     * @type {function}
     */
    function UpdateDelayedThreatNotices();


    // Another multiple inheritance
    // From NextBotCombatCharacter
    /**
     * Clear immobile status.
     * @type {function}
     */
    function ClearImmobileStatus();

    /**
     * Flag this bot for update.
     * Tip: Use in think function to update nextbots faster than nb_update_frequency.
     * @type {function}
     * @param {bool} toggle
     */
    function FlagForUpdate(toggle);

    /**
     * Get this bot's body interface.
     * @type {function}
     * @returns {INextBotComponent}
     * @nodiscard
     */
    function GetBodyInterface();

    /**
     * Get this bot's id.
     * @type {function}
     * @returns {integer}
     * @nodiscard
     */
    function GetBotId();

    /**
     * How long have we been immobile.
     * @type {function}
     * @returns {float}
     * @nodiscard
     */
    function GetImmobileDuration();

    /**
     * Return units/second below which this actor is considered immobile.
     * @type {function}
     * @returns {float}
     * @nodiscard
     */
    function GetImmobileSpeedThreshold();

    /**
     * Get this bot's intention interface.
     * @type {function}
     * @returns {INextBotComponent}
     * @nodiscard
     */
    function GetIntentionInterface();

    /**
     * Get this bot's locomotion interface.
     * @type {function}
     * @returns {ILocomotion}
     * @nodiscard
     */
    function GetLocomotionInterface();

    /**
     * Get last update tick.
     * @type {function}
     * @returns {integer}
     * @nodiscard
     */
    function GetTickLastUpdate();

    /**
     * Get this bot's vision interface.
     * @type {function}
     * @returns {INextBotComponent}
     * @nodiscard
     */
    function GetVisionInterface();

    /**
     * Return `true` if given entity is our enemy.
     * @type {function}
     * @param {CBaseEntity} entity
     * @returns {bool}
     * @nodiscard
     */
    function IsEnemy(entity);

    /**
     * Is this bot flagged for update.
     * @type {function}
     * @returns {bool}
     * @nodiscard
     */
    function IsFlaggedForUpdate();

    /**
     * Return `true` if given entity is our friend.
     * @type {function}
     * @param {CBaseEntity} entity
     * @returns {bool}
     * @nodiscard
     */
    function IsFriend(entity);

    /**
     * Return `true` if we haven't moved in awhile.
     * @type {function}
     * @returns {bool}
     * @nodiscard
     */
    function IsImmobile();
}

/**
 * An interface to manipulate the convars on the server.
 *
 * **Note**: Protected convars (e.g. `rcon_password`) cannot be accessed.
 * @type {class}
 */
class Convars {
    /**
     * Returns the convar as a bool. May return `null` if no such convar.
     * @type {function}
     * @param {convar} name
     * @returns {bool|null}
     * @nodiscard
     */
    function GetBool(name);

    /**
     * Returns the convar value for the entindex as a string. Only works on `FCVAR_USERINFO` convars.
     * @type {function}
     * @param {client_convar} name
     * @param {integer} entindex
     * @returns {string}
     * @nodiscard
     */
    function GetClientConvarValue(name, entindex);

    /**
     * Returns the convar as an integer. May return `null` if no such convar.
     *
     * **Warning**: The entire convar list is searched each time (slow). Cache results if used often.
     * @type {function}
     * @param {convar} name
     * @returns {integer|null}
     * @nodiscard
     */
    function GetInt(name);

    /**
     * Returns the convar as a string. May return `null` if no such convar.
     *
     * **Warning**: The entire convar list is searched each time (slow). Cache results if used often.
     * @type {function}
     * @param {convar} name
     * @returns {string|null}
     * @nodiscard
     */
    function GetStr(name);

    /**
     * Returns the convar as a float. May return `null` if no such convar.
     *
     * **Warning**: The entire convar list is searched each time (slow). Cache results if used often.
     * @type {function}
     * @param {convar} name
     * @returns {float|null}
     * @nodiscard
     */
    function GetFloat(name);

    /**
     * Checks if the convar is allowed to be used (in cfg/vscript_convar_allowlist.txt).
     * @type {function}
     * @param {convar} name
     * @returns {bool}
     * @nodiscard
     */
    function IsConVarOnAllowList(name);

    /**
     * Sets the value of the convar. The convar must be in cfg/vscript_convar_allowlist.txt.
     * The original value is saved and reset on map change.
     * @type {function}
     * @param {convar} name
     * @param {any} value
     */
    function SetValue(name, value);
}

/**
 * An interface to find and iterate over the script handles for the entities in play.
 * Pass `null` to the previous parameter to start an iteration.
 * @type {class}
 */
class CEntities {
    /**
     * Creates an entity by classname.
     * @type {function}
     * @param {classname} classname
     * @returns {CBaseEntity|null} `null` if no entity type could be inferred.
     */
    function CreateByClassname(classname);

    /**
     * Dispatches spawn of an entity. Use this on entities created via `CreateByClassname`.
     * @type {function}
     * @param {CBaseEntity} entity
     */
    function DispatchSpawn(entity);

    /**
     * Find entities by classname. Pass `null` to start, or previous entity to continue.
     * @type {function}
     * @param {CBaseEntity|null} previous
     * @param {classname_search} classname
     * @returns {CBaseEntity|null}
     * @nodiscard
     */
    function FindByClassname(previous, classname);

    /**
     * Find entities by classname nearest to a point within a radius.
     * @type {function}
     * @param {classname_search} classname
     * @param {Vector} center
     * @param {float} radius
     * @returns {CBaseEntity|null}
     * @nodiscard
     */
    function FindByClassnameNearest(classname, center, radius);

    /**
     * Find entities by classname within a radius. Pass `null` to start, or previous to continue.
     * @type {function}
     * @param {CBaseEntity|null} previous
     * @param {classname_search} classname
     * @param {Vector} center
     * @param {float} radius
     * @returns {CBaseEntity|null}
     * @nodiscard
     */
    function FindByClassnameWithin(previous, classname, center, radius);

    /**
     * Find entities by model keyvalue. Pass `null` to start, or previous to continue.
     * @type {function}
     * @param {CBaseEntity|null} previous
     * @param {string} model_name
     * @returns {CBaseEntity|null}
     * @nodiscard
     */
    function FindByModel(previous, model_name);

    /**
     * Find entities by targetname keyvalue. Pass `null` to start, or previous to continue.
     * @type {function}
     * @param {CBaseEntity|null} previous
     * @param {string} targetname
     * @returns {CBaseEntity|null}
     * @nodiscard
     */
    function FindByName(previous, targetname);

    /**
     * Find entities by targetname nearest to a point within a radius.
     * @type {function}
     * @param {string} targetname
     * @param {Vector} center
     * @param {float} radius
     * @returns {CBaseEntity|null}
     * @nodiscard
     */
    function FindByNameNearest(targetname, center, radius);

    /**
     * Find entities by targetname within a radius. Pass `null` to start, or previous to continue.
     * @type {function}
     * @param {CBaseEntity|null} previous
     * @param {string} targetname
     * @param {Vector} center
     * @param {float} radius
     * @returns {CBaseEntity|null}
     * @nodiscard
     */
    function FindByNameWithin(previous, targetname, center, radius);

    /**
     * Find entities by their target keyvalue. Pass `null` to start, or previous to continue.
     * @type {function}
     * @param {CBaseEntity|null} previous
     * @param {string} target
     * @returns {CBaseEntity|null}
     * @nodiscard
     */
    function FindByTarget(previous, target);

    /**
     * Find entities within a radius. Pass `null` to start, or previous to continue.
     * @type {function}
     * @param {CBaseEntity|null} previous
     * @param {Vector} center
     * @param {float} radius
     * @returns {CBaseEntity|null}
     * @nodiscard
     */
    function FindInSphere(previous, center, radius);

    /**
     * Begin an iteration over the list of entities. The first entity is always worldspawn.
     * @type {function}
     * @returns {CBaseEntity}
     * @nodiscard
     */
    function First();

    /**
     * Returns the next entity after the given one in the list.
     * @type {function}
     * @param {CBaseEntity} previous
     * @returns {CBaseEntity|null}
     * @nodiscard
     */
    function Next(previous);
}

/**
 * Script handle class for areas part of the navigation mesh.
 * @type {class}
 */
class CTFNavArea {
    /**
     * Add areas that connect TO this area by a ONE-WAY link.
     * @type {function}
     * @param {CTFNavArea} area
     * @param {integer} dir See [Constants.ENavDirType](https://developer.valvesoftware.com/wiki/Team_Fortress_2/Scripting/Script_Functions/Constants#ENavDirType)
     */
    function AddIncomingConnection(area, dir);

    /**
     * Clear TF-specific area attribute bits.
     * @type {function}
     * @param {integer} bits See [Constants.FTFNavAttributeType](https://developer.valvesoftware.com/wiki/Team_Fortress_2/Scripting/Script_Functions/Constants#FTFNavAttributeType)
     */
    function ClearAttributeTF(bits);

    /**
     * Compute closest point within the portal between areas.
     * @type {function}
     * @param {CTFNavArea} to
     * @param {integer} dir See [Constants.ENavDirType](https://developer.valvesoftware.com/wiki/Team_Fortress_2/Scripting/Script_Functions/Constants#ENavDirType)
     * @param {Vector} close_pos
     * @returns {Vector}
     * @nodiscard
     */
    function ComputeClosestPointInPortal(to, dir, close_pos);

    /**
     * Return direction from this area to the given point.
     * @type {function}
     * @param {Vector} point
     * @returns {integer}
     * @nodiscard
     */
    function ComputeDirection(point);

    /**
     * Connect this area to given area in given direction.
     * @type {function}
     * @param {CTFNavArea} area
     * @param {integer} dir See [Constants.ENavDirType](https://developer.valvesoftware.com/wiki/Team_Fortress_2/Scripting/Script_Functions/Constants#ENavDirType)
     */
    function ConnectTo(area, dir);

    /**
     * Return `true` if other area is on or above this area, but no others.
     * @type {function}
     * @param {CTFNavArea} area
     * @returns {bool}
     * @nodiscard
     */
    function Contains(area);

    /**
     * Return `true` if given point is on or above this area, but no others.
     * @type {function}
     * @param {Vector} point
     * @returns {bool}
     * @nodiscard
     */
    function ContainsOrigin(point);

    /**
     * Draw area as a filled rectangle of the given color.
     * @type {function}
     * @param {integer} r
     * @param {integer} g
     * @param {integer} b
     * @param {integer} a
     * @param {float} duration
     * @param {bool} no_depth_test
     * @param {float} margin
     */
    function DebugDrawFilled(r, g, b, a, duration, no_depth_test, margin);

    /**
     * Disconnect this area from given area.
     * @type {function}
     * @param {CTFNavArea} area
     */
    function Disconnect(area);

    /**
     * Get random origin within extent of area.
     * @type {function}
     * @returns {Vector}
     * @nodiscard
     */
    function FindRandomSpot();

    /**
     * Return the n'th adjacent area in the given direction.
     * @type {function}
     * @param {integer} dir See [Constants.ENavDirType](https://developer.valvesoftware.com/wiki/Team_Fortress_2/Scripting/Script_Functions/Constants#ENavDirType)
     * @param {integer} n
     * @returns {CTFNavArea|null}
     * @nodiscard
     */
    function GetAdjacentArea(dir, n);

    /**
     * Fills a passed in table with all adjacent areas in the given direction.
     * @type {function}
     * @param {integer} dir See [Constants.ENavDirType](https://developer.valvesoftware.com/wiki/Team_Fortress_2/Scripting/Script_Functions/Constants#ENavDirType)
     * @param {table} result
     */
    function GetAdjacentAreas(dir, result);

    /**
     * Get the number of adjacent areas in the given direction.
     * @type {function}
     * @param {integer} dir See [Constants.ENavDirType](https://developer.valvesoftware.com/wiki/Team_Fortress_2/Scripting/Script_Functions/Constants#ENavDirType)
     * @returns {integer}
     * @nodiscard
     */
    function GetAdjacentCount(dir);

    /**
     * Get area attribute bits.
     * @type {function}
     * @returns {integer} See [Constants.FNavAttributeType](https://developer.valvesoftware.com/wiki/Team_Fortress_2/Scripting/Script_Functions/Constants#FNavAttributeType)
     * @nodiscard
     */
    function GetAttributes();

    /**
     * Returns the maximum height of the obstruction above the ground.
     * @type {function}
     * @returns {float}
     * @nodiscard
     */
    function GetAvoidanceObstacleHeight();

    /**
     * Get center origin of area.
     * @type {function}
     * @returns {Vector}
     * @nodiscard
     */
    function GetCenter();

    /**
     * Get corner origin of area.
     * @type {function}
     * @param {integer} dir See [Constants.ENavDirType](https://developer.valvesoftware.com/wiki/Team_Fortress_2/Scripting/Script_Functions/Constants#ENavDirType)
     * @returns {Vector}
     * @nodiscard
     */
    function GetCorner(dir);

    /**
     * Return shortest distance between point and this area.
     * @type {function}
     * @param {Vector} pos
     * @returns {float}
     * @nodiscard
     */
    function GetDistanceSquaredToPoint(pos);

    /**
     * Returns the door entity above the area.
     * @type {function}
     * @returns {CBaseAnimating|null}
     * @nodiscard
     */
    function GetDoor();

    /**
     * Returns the elevator if in an elevator's path.
     * @type {function}
     * @returns {CBaseAnimating|null}
     * @nodiscard
     */
    function GetElevator();

    /**
     * Fills table with a collection of areas reachable via elevator from this area.
     * @type {function}
     * @param {table} result
     */
    function GetElevatorAreas(result);

    /**
     * Get area ID.
     * @type {function}
     * @returns {integer}
     * @nodiscard
     */
    function GetID();

    /**
     * Fills a passed in table with areas connected TO this area by a ONE-WAY link.
     * @type {function}
     * @param {integer} dir See [Constants.ENavDirType](https://developer.valvesoftware.com/wiki/Team_Fortress_2/Scripting/Script_Functions/Constants#ENavDirType)
     * @param {table} result
     */
    function GetIncomingConnections(dir, result);

    /**
     * Returns the area just prior to this one in the search path.
     * @type {function}
     * @returns {CTFNavArea|null}
     * @nodiscard
     */
    function GetParent();

    /**
     * Returns how we get from parent to us.
     * @type {function}
     * @returns {integer}
     * @nodiscard
     */
    function GetParentHow();

    /**
     * Get place name if it exists, `null` otherwise.
     * @type {function}
     * @returns {string|null}
     * @nodiscard
     */
    function GetPlaceName();

    /**
     * Return number of players of given team currently within this area (`0` = any/all).
     * @type {function}
     * @param {integer} team See [Constants.ETFTeam](https://developer.valvesoftware.com/wiki/Team_Fortress_2/Scripting/Script_Functions/Constants#ETFTeam)
     * @returns {integer}
     * @nodiscard
     */
    function GetPlayerCount(team);

    /**
     * Return a random adjacent area in the given direction.
     * @type {function}
     * @param {integer} dir See [Constants.ENavDirType](https://developer.valvesoftware.com/wiki/Team_Fortress_2/Scripting/Script_Functions/Constants#ENavDirType)
     * @returns {CTFNavArea|null}
     * @nodiscard
     */
    function GetRandomAdjacentArea(dir);

    /**
     * Return the area size along the X axis.
     * @type {function}
     * @returns {float}
     * @nodiscard
     */
    function GetSizeX();

    /**
     * Return the area size along the Y axis.
     * @type {function}
     * @returns {float}
     * @nodiscard
     */
    function GetSizeY();

    /**
     * Gets the travel distance to the MvM bomb target.
     * @type {function}
     * @returns {float}
     * @nodiscard
     */
    function GetTravelDistanceToBombTarget();

    /**
     * Return Z of area at (x,y) of 'pos'.
     * @type {function}
     * @param {Vector} pos
     * @returns {float}
     * @nodiscard
     */
    function GetZ(pos);

    /**
     * Has TF-specific area attribute bits of the given ones.
     * @type {function}
     * @param {integer} bits See [Constants.FTFNavAttributeType](https://developer.valvesoftware.com/wiki/Team_Fortress_2/Scripting/Script_Functions/Constants#FTFNavAttributeType)
     * @returns {bool}
     * @nodiscard
     */
    function HasAttributeTF(bits);

    /**
     * Has area attribute bits of the given ones.
     * @type {function}
     * @param {integer} bits See [Constants.FNavAttributeType](https://developer.valvesoftware.com/wiki/Team_Fortress_2/Scripting/Script_Functions/Constants#FNavAttributeType)
     * @returns {bool}
     * @nodiscard
     */
    function HasAttributes(bits);

    /**
     * Returns `true` if there's a large, immobile object obstructing this area.
     * @type {function}
     * @param {float} max_height
     * @returns {bool}
     * @nodiscard
     */
    function HasAvoidanceObstacle(max_height);

    /**
     * Return `true` if team is blocked in this area.
     * @type {function}
     * @param {integer} team See [Constants.ETFTeam](https://developer.valvesoftware.com/wiki/Team_Fortress_2/Scripting/Script_Functions/Constants#ETFTeam)
     * @param {bool} affects_flow
     * @returns {bool}
     * @nodiscard
     */
    function IsBlocked(team, affects_flow);

    /**
     * Returns `true` if area is a bottleneck.
     * @type {function}
     * @returns {bool}
     * @nodiscard
     */
    function IsBottleneck();

    /**
     * Return `true` if given area is completely visible from somewhere in this area.
     * @type {function}
     * @param {integer} team See [Constants.ETFTeam](https://developer.valvesoftware.com/wiki/Team_Fortress_2/Scripting/Script_Functions/Constants#ETFTeam)
     * @returns {bool}
     * @nodiscard
     */
    function IsCompletelyVisibleToTeam(team);

    /**
     * Return `true` if this area is connected to other area in given direction.
     * @type {function}
     * @param {CBaseEntity} area
     * @param {integer} dir See [Constants.ENavDirType](https://developer.valvesoftware.com/wiki/Team_Fortress_2/Scripting/Script_Functions/Constants#ENavDirType)
     * @returns {bool}
     * @nodiscard
     */
    function IsConnected(area, dir);

    /**
     * Return `true` if this area and given area are approximately co-planar.
     * @type {function}
     * @param {CBaseEntity} area
     * @returns {bool}
     * @nodiscard
     */
    function IsCoplanar(area);

    /**
     * Return `true` if this area is marked to have continuous damage.
     * @type {function}
     * @returns {bool}
     * @nodiscard
     */
    function IsDamaging();

    /**
     * Return `true` if this area is badly formed.
     * @type {function}
     * @returns {bool}
     * @nodiscard
     */
    function IsDegenerate();

    /**
     * Return `true` if there are no bi-directional links on the given side.
     * @type {function}
     * @param {integer} dir See [Constants.ENavDirType](https://developer.valvesoftware.com/wiki/Team_Fortress_2/Scripting/Script_Functions/Constants#ENavDirType)
     * @returns {bool}
     * @nodiscard
     */
    function IsEdge(dir);

    /**
     * Return `true` if this area is approximately flat.
     * @type {function}
     * @returns {bool}
     * @nodiscard
     */
    function IsFlat();

    /**
     * Return `true` if `area` overlaps our 2D extents.
     * @type {function}
     * @param {CBaseEntity} area
     * @returns {bool}
     * @nodiscard
     */
    function IsOverlapping(area);

    /**
     * Return `true` if `pos` is within 2D extents of area.
     * @type {function}
     * @param {Vector} pos
     * @param {float} tolerance
     * @returns {bool}
     * @nodiscard
     */
    function IsOverlappingOrigin(pos, tolerance);

    /**
     * Return `true` if any portion of this area is visible to anyone on the given team.
     * @type {function}
     * @param {integer} team See [Constants.ETFTeam](https://developer.valvesoftware.com/wiki/Team_Fortress_2/Scripting/Script_Functions/Constants#ETFTeam)
     * @returns {bool}
     * @nodiscard
     */
    function IsPotentiallyVisibleToTeam(team);

    /**
     * Is this area reachable by the given team?
     * @type {function}
     * @param {integer} team See [Constants.ETFTeam](https://developer.valvesoftware.com/wiki/Team_Fortress_2/Scripting/Script_Functions/Constants#ETFTeam)
     * @returns {bool}
     * @nodiscard
     */
    function IsReachableByTeam(team);

    /**
     * Return `true` if this area is approximately square.
     * @type {function}
     * @returns {bool}
     * @nodiscard
     */
    function IsRoughlySquare();

    /**
     * Is this nav area marked with the current marking scope?
     * @type {function}
     * @returns {bool}
     * @nodiscard
     */
    function IsTFMarked();

    /**
     * Return `true` if area is underwater.
     * @type {function}
     * @returns {bool}
     * @nodiscard
     */
    function IsUnderwater();

    /**
     * Returns `true` if area is valid for wandering population.
     * @type {function}
     * @returns {bool}
     * @nodiscard
     */
    function IsValidForWanderingPopulation();

    /**
     * Return `true` if area is visible from the given eyepoint.
     * @type {function}
     * @param {Vector} point
     * @returns {bool}
     * @nodiscard
     */
    function IsVisible(point);

    /**
     * Mark this area as blocked for team.
     * @type {function}
     * @param {integer} team See [Constants.ETFTeam](https://developer.valvesoftware.com/wiki/Team_Fortress_2/Scripting/Script_Functions/Constants#ETFTeam)
     */
    function MarkAsBlocked(team);

    /**
     * Mark this area is damaging for the next 'duration' seconds.
     * @type {function}
     * @param {float} duration
     */
    function MarkAsDamaging(duration);

    /**
     * Marks the obstructed status of the nav area.
     * @type {function}
     * @param {float} height
     */
    function MarkObstacleToAvoid(height);

    /**
     * Removes area attribute bits.
     * @type {function}
     * @param {integer} bits See [Constants.FNavAttributeType](https://developer.valvesoftware.com/wiki/Team_Fortress_2/Scripting/Script_Functions/Constants#FNavAttributeType)
     */
    function RemoveAttributes(bits);

    /**
     * Removes all connections in directions to left and right of specified direction.
     * @type {function}
     * @param {integer} dir See [Constants.ENavDirType](https://developer.valvesoftware.com/wiki/Team_Fortress_2/Scripting/Script_Functions/Constants#ENavDirType)
     */
    function RemoveOrthogonalConnections(dir);

    /**
     * Set TF-specific area attributes.
     * @type {function}
     * @param {integer} bits See [Constants.FTFNavAttributeType](https://developer.valvesoftware.com/wiki/Team_Fortress_2/Scripting/Script_Functions/Constants#FTFNavAttributeType)
     */
    function SetAttributeTF(bits);

    /**
     * Set area attribute bits.
     * @type {function}
     * @param {integer} bits See [Constants.FNavAttributeType](https://developer.valvesoftware.com/wiki/Team_Fortress_2/Scripting/Script_Functions/Constants#FNavAttributeType)
     */
    function SetAttributes(bits);

    /**
     * Set place name. Pass `null` to clear.
     * @type {function}
     * @param {string} name
     */
    function SetPlaceName(name);

    /**
     * Mark this nav area with the current marking scope.
     * @type {function}
     */
    function TFMark();

    /**
     * Unblocks this area.
     * @type {function}
     */
    function UnblockArea();
}

/**
 * An interface to collect nav areas from, especially for pathfinding needs.
 * @type {class}
 */
class CNavMesh {
    /**
     * Get nav area from ray.
     * @type {function}
     * @param {Vector} start_pos
     * @param {Vector} end_pos
     * @param {CTFNavArea|null} ignore_area
     * @returns {CTFNavArea|null}
     * @nodiscard
     */
    function FindNavAreaAlongRay(start_pos, end_pos, ignore_area);

    /**
     * Fills a passed in table of all nav areas.
     * @type {function}
     * @param {table} result Resulting shape: `{"area0": CTFNavArea, "area1": CTFNavArea, ...}`
     */
    function GetAllAreas(result);

    /**
     * Fills a passed in table of all nav areas that have the specified attributes.
     * @type {function}
     * @param {integer} bits See [Constants.FNavAttributeType](https://developer.valvesoftware.com/wiki/Team_Fortress_2/Scripting/Script_Functions/Constants#FNavAttributeType)
     * @param {table} result
     */
    function GetAreasWithAttributes(bits, result);

    /**
     * Given a position in the world, return the nav area closest to or below that height.
     * @type {function}
     * @param {Vector} origin
     * @param {float} beneath
     * @returns {CTFNavArea|null}
     * @nodiscard
     */
    function GetNavArea(origin, beneath);

    /**
     * Get nav area by ID.
     * @type {function}
     * @param {integer} area_id
     * @returns {CTFNavArea|null}
     * @nodiscard
     */
    function GetNavAreaByID(area_id);

    /**
     * Return total number of nav areas.
     * @type {function}
     * @returns {integer}
     * @nodiscard
     */
    function GetNavAreaCount();

    /**
     * Fills the table with areas from a path.
     *
     * **Note**: The areas are passed from end area to the start area.
     * @type {function}
     * @param {CTFNavArea} start_area
     * @param {CTFNavArea} end_area
     * @param {Vector} goal_pos
     * @param {float} max_path_length
     * @param {integer} team See [Constants.ETFTeam](https://developer.valvesoftware.com/wiki/Team_Fortress_2/Scripting/Script_Functions/Constants#ETFTeam)
     * @param {bool} ignore_nav_blockers
     * @param {table} result
     * @returns {bool} Whether a path was found.
     */
    function GetNavAreasFromBuildPath(start_area, end_area, goal_pos, max_path_length, team, ignore_nav_blockers, result);

    /**
     * Fills a passed in table of nav areas within radius.
     * @type {function}
     * @param {Vector} origin
     * @param {float} radius
     * @param {table} result
     */
    function GetNavAreasInRadius(origin, radius, result);

    /**
     * Fills passed in table with areas overlapping entity's extent.
     * @type {function}
     * @param {CBaseEntity} entity
     * @param {table} result
     */
    function GetNavAreasOverlappingEntityExtent(entity, result);

    /**
     * Given a position in the world, return the nav area closest to or below that height.
     * @type {function}
     * @param {Vector} origin
     * @param {float} max_distance
     * @param {bool} check_los
     * @param {bool} check_ground
     * @returns {CTFNavArea|null}
     * @nodiscard
     */
    function GetNearestNavArea(origin, max_distance, check_los, check_ground);

    /**
     * Fills a passed in table of all obstructing entities.
     * @type {function}
     * @param {table} result
     */
    function GetObstructingEntities(result);

    /**
     * Returns `true` if a path exists.
     * @type {function}
     * @param {CTFNavArea} start_area
     * @param {CTFNavArea} end_area
     * @param {Vector} goal_pos
     * @param {float} max_path_length
     * @param {integer} team See [Constants.ETFTeam](https://developer.valvesoftware.com/wiki/Team_Fortress_2/Scripting/Script_Functions/Constants#ETFTeam)
     * @param {bool} ignore_nav_blockers
     * @returns {bool}
     * @nodiscard
     */
    function NavAreaBuildPath(start_area, end_area, goal_pos, max_path_length, team, ignore_nav_blockers);

    /**
     * Compute distance between two areas.
     * @type {function}
     * @param {CTFNavArea} start_area
     * @param {CTFNavArea} end_area
     * @param {float} max_path_length
     * @returns {float} `-1.0` if can't reach `end_area` from `start_area`.
     * @nodiscard
     */
    function NavAreaTravelDistance(start_area, end_area, max_path_length);

    /**
     * Registers avoidance obstacle.
     * @type {function}
     * @param {CBaseEntity} entity
     */
    function RegisterAvoidanceObstacle(entity);

    /**
     * Unregisters avoidance obstacle.
     * @type {function}
     * @param {CBaseEntity} entity
     */
    function UnregisterAvoidanceObstacle(entity);
}

/**
 * Allows reading and updating the network properties and data-maps of an entity.
 * @type {class}
 */
class CNetPropManager {
    /**
     * Returns the size of a netprop array, or `-1`.
     * @type {function}
     * @param {CBaseEntity} entity
     * @param {property_array} property_name
     * @returns {integer}
     * @nodiscard
     */
    function GetPropArraySize(entity, property_name);

    /**
     * Reads an `EHANDLE`-valued netprop.
     * @type {function}
     * @param {CBaseEntity} entity
     * @param {entity_property} property_name
     * @returns {CBaseEntity|null} `null` if property is not found.
     * @nodiscard
     */
    function GetPropEntity(entity, property_name);

    /**
     * Reads an `EHANDLE`-valued netprop from an array.
     * @type {function}
     * @param {CBaseEntity} entity
     * @param {entity_array_property} property_name
     * @param {integer} array_element
     * @returns {CBaseEntity|null} `null` if not found.
     * @nodiscard
     */
    function GetPropEntityArray(entity, property_name, array_element);

    /**
     * Reads a boolean-valued netprop.
     * @type {function}
     * @param {CBaseEntity} entity
     * @param {bool_property} property_name
     * @returns {bool} `false` if property is not found.
     * @nodiscard
     */
    function GetPropBool(entity, property_name);

    /**
     * Reads a boolean-valued netprop from an array.
     * @type {function}
     * @param {CBaseEntity} entity
     * @param {bool_array_property} property_name
     * @param {integer} array_element
     * @returns {bool} `false` if not found.
     * @nodiscard
     */
    function GetPropBoolArray(entity, property_name, array_element);

    /**
     * Reads a float-valued netprop.
     * @type {function}
     * @param {CBaseEntity} entity
     * @param {float_property} property_name
     * @returns {float} `-1.0` if property is not found.
     * @nodiscard
     */
    function GetPropFloat(entity, property_name);

    /**
     * Reads a float-valued netprop from an array.
     * @type {function}
     * @param {CBaseEntity} entity
     * @param {float_array_property} property_name
     * @param {integer} array_element
     * @returns {float} `-1.0` if not found.
     * @nodiscard
     */
    function GetPropFloatArray(entity, property_name, array_element);

    /**
     * Fills in a passed table with property info for the provided entity.
     * @type {function}
     * @param {CBaseEntity} entity
     * @param {property} property_name
     * @param {integer} array_element
     * @param {table} result
     * @returns {bool}
     */
    function GetPropInfo(entity, property_name, array_element, result);

    /**
     * Reads an integer-valued netprop.
     * @type {function}
     * @param {CBaseEntity} entity
     * @param {integer_property} property_name
     * @returns {integer} `-1` if property is not found.
     * @nodiscard
     */
    function GetPropInt(entity, property_name);

    /**
     * Reads an integer-valued netprop from an array.
     * @type {function}
     * @param {CBaseEntity} entity
     * @param {integer_array_property} property_name
     * @param {integer} array_element
     * @returns {integer} `-1` if not found.
     * @nodiscard
     */
    function GetPropIntArray(entity, property_name, array_element);

    /**
     * Reads a string-valued netprop.
     * @type {function}
     * @param {CBaseEntity} entity
     * @param {string_property} property_name
     * @returns {string} Empty string if property is not found.
     * @nodiscard
     */
    function GetPropString(entity, property_name);

    /**
     * Reads a string-valued netprop from an array.
     * @type {function}
     * @param {CBaseEntity} entity
     * @param {string_array_property} property_name
     * @param {integer} array_element
     * @returns {string} Empty string if not found.
     * @nodiscard
     */
    function GetPropStringArray(entity, property_name, array_element);

    /**
     * Returns the name of the netprop type as a string.
     * @type {function}
     * @param {CBaseEntity} entity
     * @param {property} property_name
     * @returns {string|null} `null` if not found.
     * @nodiscard
     */
    function GetPropType(entity, property_name);

    /**
     * Reads a 3D vector-valued netprop.
     * @type {function}
     * @param {CBaseEntity} entity
     * @param {vector_property} property_name
     * @returns {Vector} `Vector(0,0,0)` if not found.
     * @nodiscard
     */
    function GetPropVector(entity, property_name);

    /**
     * Reads a 3D vector-valued netprop from an array.
     * @type {function}
     * @param {CBaseEntity} entity
     * @param {vector_array_property} property_name
     * @param {integer} array_element
     * @returns {Vector} `Vector(0,0,0)` if not found.
     * @nodiscard
     */
    function GetPropVectorArray(entity, property_name, array_element);

    /**
     * Fills in a passed table with all props of a specified type.
     * @type {function}
     * @param {CBaseEntity} entity
     * @param {integer} prop_type `0` = SendTable, `1` = DataMap.
     * @param {table} result
     */
    function GetTable(entity, prop_type, result);

    /**
     * Checks if a netprop exists.
     * @type {function}
     * @param {CBaseEntity} entity
     * @param {property} property_name
     * @returns {bool}
     * @nodiscard
     */
    function HasProp(entity, property_name);

    /**
     * Sets a netprop to the specified boolean.
     * @type {function}
     * @param {CBaseEntity} entity
     * @param {bool_property} property_name
     * @param {bool} value
     */
    function SetPropBool(entity, property_name, value);

    /**
     * Sets a netprop from an array to the specified boolean.
     * @type {function}
     * @param {CBaseEntity} entity
     * @param {bool_array_property} property_name
     * @param {bool} value
     * @param {integer} array_element
     */
    function SetPropBoolArray(entity, property_name, value, array_element);

    /**
     * Sets an `EHANDLE`-valued netprop to reference the specified entity.
     * @type {function}
     * @param {CBaseEntity} entity
     * @param {entity_property} property_name
     * @param {CBaseEntity|null} value
     */
    function SetPropEntity(entity, property_name, value);

    /**
     * Sets an `EHANDLE`-valued netprop from an array to reference the specified entity.
     * @type {function}
     * @param {CBaseEntity} entity
     * @param {entity_array_property} property_name
     * @param {CBaseEntity|null} value
     * @param {integer} array_element
     */
    function SetPropEntityArray(entity, property_name, value, array_element);

    /**
     * Sets a netprop to the specified float.
     * @type {function}
     * @param {CBaseEntity} entity
     * @param {float_property} property_name
     * @param {float} value
     */
    function SetPropFloat(entity, property_name, value);

    /**
     * Sets a netprop from an array to the specified float.
     * @type {function}
     * @param {CBaseEntity} entity
     * @param {float_array_property} property_name
     * @param {float} value
     * @param {integer} array_element
     */
    function SetPropFloatArray(entity, property_name, value, array_element);

    /**
     * Sets a netprop to the specified integer.
     *
     * **Warning**: Do not override `m_iTeamNum` netprops on players or Engineer buildings permanently.
     * @type {function}
     * @param {CBaseEntity} entity
     * @param {integer_property} property_name
     * @param {integer} value
     */
    function SetPropInt(entity, property_name, value);

    /**
     * Sets a netprop from an array to the specified integer.
     * @type {function}
     * @param {CBaseEntity} entity
     * @param {integer_array_property} property_name
     * @param {integer} value
     * @param {integer} array_element
     */
    function SetPropIntArray(entity, property_name, value, array_element);

    /**
     * Sets a netprop to the specified string.
     * @type {function}
     * @param {CBaseEntity} entity
     * @param {string_property} property_name
     * @param {string|null} value
     */
    function SetPropString(entity, property_name, value);

    /**
     * Sets a netprop from an array to the specified string.
     * @type {function}
     * @param {CBaseEntity} entity
     * @param {string_array_property} property_name
     * @param {string|null} value
     * @param {integer} array_element
     */
    function SetPropStringArray(entity, property_name, value, array_element);

    /**
     * Sets a netprop to the specified vector.
     * @type {function}
     * @param {CBaseEntity} entity
     * @param {vector_property} property_name
     * @param {Vector} value
     */
    function SetPropVector(entity, property_name, value);

    /**
     * Sets a netprop from an array to the specified vector.
     * @type {function}
     * @param {CBaseEntity} entity
     * @param {vector_array_property} property_name
     * @param {Vector} value
     * @param {integer} array_element
     */
    function SetPropVectorArray(entity, property_name, value, array_element);
}

/**
 * Allows reading and manipulation of entity output data.
 * @type {class}
 */
class CScriptEntityOutputs {
    /**
     * Adds a new output to the entity.
     * @type {function}
     * @param {CBaseEntity} entity
     * @param {string} output_name
     * @param {string} targetname
     * @param {output} input_name
     * @param {string|null} parameter
     * @param {float} delay
     * @param {integer} times_to_fire
     */
    function AddOutput(entity, output_name, targetname, input_name, parameter, delay, times_to_fire);

    /**
     * Returns the number of array elements.
     * @type {function}
     * @param {CBaseEntity} entity
     * @param {output} output_name
     * @returns {integer}
     */
    function GetNumElements(entity, output_name);

    /**
     * Fills the passed table with output information.
     * @type {function}
     * @param {CBaseEntity} entity
     * @param {output} output_name
     * @param {table} result
     * @param {integer} array_element
     */
    function GetOutputTable(entity, output_name, result, array_element);

    /**
     * Returns `true` if an action exists for the output.
     * @type {function}
     * @param {CBaseEntity} entity
     * @param {output} output_name
     * @returns {bool}
     * @nodiscard
     */
    function HasAction(entity, output_name);

    /**
     * Returns `true` if the output exists.
     * @type {function}
     * @param {CBaseEntity} entity
     * @param {output} output_name
     * @returns {bool}
     * @nodiscard
     */
    function HasOutput(entity, output_name);

    /**
     * Removes an output from the entity.
     * @type {function}
     * @param {CBaseEntity} entity
     * @param {string} output_name
     * @param {string} targetname
     * @param {output} input_name
     * @param {string|null} parameter
     */
    function RemoveOutput(entity, output_name, targetname, input_name, parameter);
}

/**
 * Script handle representation of a model's $keyvalues block.
 * @type {class}
 */
class CScriptKeyValues {
    /**
     * Find a sub key by the key name.
     * @type {function}
     * @param {string} key
     * @returns {CScriptKeyValues|null}
     * @nodiscard
     */
    function FindKey(key);

    /**
     * Return the first sub key object.
     * @type {function}
     * @returns {CScriptKeyValues|null}
     * @nodiscard
     */
    function GetFirstSubKey();

    /**
     * Return the key value as a bool.
     * @type {function}
     * @param {string} key
     * @returns {bool}
     * @nodiscard
     */
    function GetKeyBool(key);

    /**
     * Return the key value as a float.
     * @type {function}
     * @param {string} key
     * @returns {float}
     * @nodiscard
     */
    function GetKeyFloat(key);

    /**
     * Return the key value as an integer.
     * @type {function}
     * @param {string} key
     * @returns {integer}
     * @nodiscard
     */
    function GetKeyInt(key);

    /**
     * Return the key value as a string.
     * @type {function}
     * @param {string} key
     * @returns {string}
     * @nodiscard
     */
    function GetKeyString(key);

    /**
     * Return the next neighbor key object.
     * @type {function}
     * @returns {CScriptKeyValues|null}
     * @nodiscard
     */
    function GetNextKey();

    /**
     * Returns `true` if the named key has no value.
     * @type {function}
     * @param {string} key
     * @returns {bool}
     * @nodiscard
     */
    function IsKeyEmpty(key);

    /**
     * Whether the handle belongs to a valid key.
     * @type {function}
     * @returns {bool}
     * @nodiscard
     */
    function IsValid();

    /**
     * Releases the contents of the instance.
     * @type {function}
     */
    function ReleaseKeyValues();
}

/**
 * Tracks if any player is using voice and for how long.
 * @type {class}
 */
class CPlayerVoiceListener {
    /**
     * Returns the number of seconds the player has been continuously speaking.
     * @type {function}
     * @param {integer} player_index
     * @returns {float}
     * @nodiscard
     */
    function GetPlayerSpeechDuration(player_index);

    /**
     * Returns whether the player specified is speaking.
     * @type {function}
     * @param {integer} player_index
     * @returns {bool}
     * @nodiscard
     */
    function IsPlayerSpeaking(player_index);
}

/**
 * Script handle class for env_entity_maker.
 * @type {class}
 */
class CEnvEntityMaker extends CBaseEntity {
    /**
     * Retrieve the script-side data associated with an entity.
     * @override
     * @type {function}
     * @returns {table|null}
     * @nodiscard
     */
    function GetScriptScope() {
        return {
            /** @type {this} */
            self = null
            /** @type {string} */
            __vname = null
            /** @type {integer} */
            __vrefs = null
        }
    }

    /**
     * Create an entity at the location of the maker.
     * @type {function}
     */
    function SpawnEntity();

    /**
     * Create an entity at the location of a specified entity instance.
     * @type {function}
     * @param {CBaseEntity} entity
     */
    function SpawnEntityAtEntityOrigin(entity);

    /**
     * Create an entity at a specified location and orientation.
     * @type {function}
     * @param {Vector} origin
     * @param {Vector} orientation Euler angle in degrees (pitch, yaw, roll)
     */
    function SpawnEntityAtLocation(origin, orientation);

    /**
     * Create an entity at the location of a named entity.
     * @type {function}
     * @param {string} targetname
     */
    function SpawnEntityAtNamedEntityOrigin(targetname);
}

/**
 * Script handle class for func_tracktrain.
 * @type {class}
 */
class CFuncTrackTrain extends CBaseEntity {
    /**
     * Get a position on the track X seconds in the future.
     * @type {function}
     * @param {float} x
     * @param {float} speed
     * @returns {Vector}
     */
    function GetFuturePosition(x, speed);
}

/**
 * Script handle class for scripted_scene (VCD data).
 * @type {class}
 */
class CSceneEntity extends CBaseEntity {
    /**
     * Retrieve the script-side data associated with an entity.
     * @override
     * @type {function}
     * @returns {table|null}
     * @nodiscard
     */
    function GetScriptScope() {
        return {
            /** @type {this} */
            self = null
            /** @type {string} */
            __vname = null
            /** @type {integer} */
            __vrefs = null
        }
    }

    /**
     * Adds a team (by index) to the broadcast list.
     * @type {function}
     * @param {integer} index
     */
    function AddBroadcastTeamTarget(index);

    /**
     * Returns length of this scene in seconds.
     * @type {function}
     * @returns {float}
     */
    function EstimateLength();

    /**
     * Given an entity reference such as !target, get actual entity from scene object.
     * @type {function}
     * @param {string} reference
     * @returns {CBaseEntity|null}
     */
    function FindNamedEntity(reference);

    /**
     * If this scene is currently paused.
     * @type {function}
     * @returns {bool}
     */
    function IsPaused();

    /**
     * If this scene is currently playing.
     * @type {function}
     * @returns {bool}
     */
    function IsPlayingBack();

    /**
     * Given a dummy scene name and a vcd string, load the scene.
     * @type {function}
     * @param {string} scene_name
     * @param {string} scene
     * @returns {bool}
     */
    function LoadSceneFromString(scene_name, scene);

    /**
     * Removes a team (by index) from the broadcast list.
     * @type {function}
     * @param {integer} index
     */
    function RemoveBroadcastTeamTarget(index);
}

/**
 * @type {class}
 */
class CCallChainer {
    /**
     * Contains names of unprefixed functions, each with an array of functions to call.
     * @type {table}
     */
    chains = null

    /**
     * Prefix that functions should have to be added into the chains table. Set by the constructor.
     * @type {string}
     */
    prefix = null

    /**
     * If set, seek functions in this scope instead. Set by the constructor.
     * @type {table|null}
     */
    scope = null

    /**
     * Creates a CCallChainer object that'll collect functions that have a matching prefix in the given scope.
     * @type {function}
     * @param {string} function_prefix
     * @param {table|null} scope Defaults to `null`
     */
    constructor(function_prefix, scope = null);

    /**
     * Search for all non-native functions with matching prefixes, then push them into the chains table.
     * @type {function}
     */
    function PostScriptExecute();

    /**
     * Find an unprefixed function name in the chains table and call it with the given arguments.
     * @type {function}
     * @param {string} event
     * @varargs {any}
     * @returns {bool}
     */
    function Call(event, ...);
}

/**
 * @type {class}
 */
class CSimpleCallChainer {
    /**
     * All functions to be called by the Call() method.
     * @type {array}
     */
    chains = null

    /**
     * If set, names of non-native functions and prefix must be an exact match. Set by the constructor.
     * @type {bool}
     */
    exact_match = null

    /**
     * Prefix that functions should have to be added into the chain array. Set by the constructor.
     * @type {string}
     */
    prefix = null

    /**
     * If set, seek functions in this scope instead. Set by the constructor.
     * @type {table|null}
     */
    scope = null

    /**
     * Creates a CSimpleCallChainer object that'll collect functions that have a matching prefix in the given scope, unless it seek for an exact name match.
     * @type {function}
     * @param {string} function_prefix
     * @param {table|null} scope Defaults to `null`
     * @param {bool} exactMatch Defaults to `false`
     */
    constructor(function_prefix, scope = null, exactMatch = false);

    /**
     * Begin searching for all non-native functions with matching prefixes, then push them into the chain array.
     * @type {function}
     */
    function PostScriptExecute();

    /**
     * Call all functions inside the chain array with the given arguments.
     * @type {function}
     * @varargs {any}
     * @returns {bool}
     */
    function Call(...);
}

/**
 * Script handle class for non-playable combat characters operating under the NextBot system.
 * @type {class}
 */
class NextBotCombatCharacter extends CBaseCombatCharacter {
    /**
     * Retrieve the script-side data associated with an entity.
     * @override
     * @type {function}
     * @returns {table|null}
     * @nodiscard
     */
    function GetScriptScope() {
        return {
            /** @type {this} */
            self = null
            /** @type {string} */
            __vname = null
            /** @type {integer} */
            __vrefs = null
        }
    }

    /**
     * Clear immobile status.
     * @type {function}
     */
    function ClearImmobileStatus();

    /**
     * Flag this bot for update.
     * Tip: Use in think function to update nextbots faster than nb_update_frequency.
     * @type {function}
     * @param {bool} toggle
     */
    function FlagForUpdate(toggle);

    /**
     * Get this bot's body interface.
     * @type {function}
     * @returns {INextBotComponent}
     * @nodiscard
     */
    function GetBodyInterface();

    /**
     * Get this bot's id.
     * @type {function}
     * @returns {integer}
     * @nodiscard
     */
    function GetBotId();

    /**
     * How long have we been immobile.
     * @type {function}
     * @returns {float}
     * @nodiscard
     */
    function GetImmobileDuration();

    /**
     * Return units/second below which this actor is considered immobile.
     * @type {function}
     * @returns {float}
     * @nodiscard
     */
    function GetImmobileSpeedThreshold();

    /**
     * Get this bot's intention interface.
     * @type {function}
     * @returns {INextBotComponent}
     * @nodiscard
     */
    function GetIntentionInterface();

    /**
     * Get this bot's locomotion interface.
     * @type {function}
     * @returns {ILocomotion}
     * @nodiscard
     */
    function GetLocomotionInterface();

    /**
     * Get last update tick.
     * @type {function}
     * @returns {integer}
     * @nodiscard
     */
    function GetTickLastUpdate();

    /**
     * Get this bot's vision interface.
     * @type {function}
     * @returns {INextBotComponent}
     * @nodiscard
     */
    function GetVisionInterface();

    /**
     * Return `true` if given entity is our enemy.
     * @type {function}
     * @param {CBaseEntity} entity
     * @returns {bool}
     * @nodiscard
     */
    function IsEnemy(entity);

    /**
     * Is this bot flagged for update.
     * @type {function}
     * @returns {bool}
     * @nodiscard
     */
    function IsFlaggedForUpdate();

    /**
     * Return `true` if given entity is our friend.
     * @type {function}
     * @param {CBaseEntity} entity
     * @returns {bool}
     * @nodiscard
     */
    function IsFriend(entity);

    /**
     * Return `true` if we haven't moved in awhile.
     * @type {function}
     * @returns {bool}
     * @nodiscard
     */
    function IsImmobile();
}

/**
 * Base class intended for custom NPCs. Officially used as part of MvM tank.
 * @type {class}
 */
class CTFBaseBoss extends NextBotCombatCharacter {
    /**
     * Retrieve the script-side data associated with an entity.
     * @override
     * @type {function}
     * @returns {table|null}
     * @nodiscard
     */
    function GetScriptScope() {
        return {
            /** @type {this} */
            self = null
            /** @type {string} */
            __vname = null
            /** @type {integer} */
            __vrefs = null
        }
    }

    /**
     * Sets whether the entity should push away players intersecting its bounding box. On by default.
     * @type {function}
     * @param {bool} toggle
     */
    function SetResolvePlayerCollisions(toggle);
}

/**
 * Base script handle class for any interfaces belonging to a NextBotCombatCharacter entity.
 * @type {class}
 */
class INextBotComponent {
    /**
     * Recomputes the component update interval.
     * @type {function}
     * @returns {bool}
     */
    function ComputeUpdateInterval();

    /**
     * Returns the component update interval.
     * @type {function}
     * @returns {float}
     */
    function GetUpdateInterval();

    /**
     * Resets the internal update state.
     * @type {function}
     */
    function Reset();
}

/**
 * The interface for interacting with a specific NextBot's movement brain.
 * @type {class}
 */
class ILocomotion extends INextBotComponent {
    /**
     * The primary locomotive method. Move towards goal position.
     * Tip: Put in a think function to make the entity move smoothly.
     * @type {function}
     * @param {Vector} goal
     * @param {float} goal_weight
     */
    function Approach(goal, goal_weight);

    /**
     * Reset stuck status to un-stuck.
     * @type {function}
     * @param {string} reason
     */
    function ClearStuckStatus(reason);

    /**
     * Initiate a jump to an adjacent high ledge.
     * @type {function}
     * @param {Vector} goal_pos
     * @param {Vector} goal_forward
     * @param {CBaseEntity} obstacle
     * @returns {bool} `false` if climb can't start.
     */
    function ClimbUpToLedge(goal_pos, goal_forward, obstacle);

    /**
     * Returns `false` if no time has elapsed.
     * @type {function}
     * @returns {bool}
     * @nodiscard
     */
    function ComputeUpdateInterval();

    /**
     * Move the bot to the precise given position immediately, updating internal state.
     * @type {function}
     * @param {Vector} pos
     */
    function DriveTo(pos);

    /**
     * Rotate body to face towards target.
     * Tip: Put in a think function for smooth rotation.
     * @type {function}
     * @param {Vector} target
     */
    function FaceTowards(target);

    /**
     * If the locomotor cannot jump over the gap, returns the fraction of the jumpable ray.
     * @type {function}
     * @param {Vector} from
     * @param {Vector} to
     * @returns {float}
     * @nodiscard
     */
    function FractionPotentialGap(from, to);

    /**
     * If the locomotor could not move along the line given, returns the fraction of the walkable ray.
     * @type {function}
     * @param {Vector} from
     * @param {Vector} to
     * @param {bool} immediately
     * @returns {float}
     * @nodiscard
     */
    function FractionPotentiallyTraversable(from, to, immediately);

    /**
     * Distance at which we will die if we fall.
     * @type {function}
     * @returns {float}
     * @nodiscard
     */
    function GetDeathDropHeight();

    /**
     * Get desired speed for locomotor movement.
     * @type {function}
     * @returns {float}
     * @nodiscard
     */
    function GetDesiredSpeed();

    /**
     * Return position of feet - the driving point where the bot contacts the ground.
     * @type {function}
     * @returns {Vector}
     * @nodiscard
     */
    function GetFeet();

    /**
     * Return the current ground entity or `null` if not on the ground.
     * @type {function}
     * @returns {CBaseEntity|null}
     * @nodiscard
     */
    function GetGround();

    /**
     * Return unit vector in XY plane describing direction of motion.
     * @type {function}
     * @returns {Vector}
     * @nodiscard
     */
    function GetGroundMotionVector();

    /**
     * Surface normal of the ground we are in contact with.
     * @type {function}
     * @returns {Vector}
     * @nodiscard
     */
    function GetGroundNormal();

    /**
     * Return current world space speed in XY plane.
     * @type {function}
     * @returns {float}
     * @nodiscard
     */
    function GetGroundSpeed();

    /**
     * Return maximum acceleration of locomotor.
     * @type {function}
     * @returns {float}
     * @nodiscard
     */
    function GetMaxAcceleration();

    /**
     * Return maximum deceleration of locomotor.
     * @type {function}
     * @returns {float}
     * @nodiscard
     */
    function GetMaxDeceleration();

    /**
     * Return maximum height of a jump.
     * @type {function}
     * @returns {float}
     * @nodiscard
     */
    function GetMaxJumpHeight();

    /**
     * Return unit vector describing our direction of motion.
     * @type {function}
     * @returns {Vector}
     * @nodiscard
     */
    function GetMotionVector();

    /**
     * Get maximum running speed.
     * @type {function}
     * @returns {float}
     * @nodiscard
     */
    function GetRunSpeed();

    /**
     * Return current world space speed (magnitude of velocity).
     * @type {function}
     * @returns {float}
     * @nodiscard
     */
    function GetSpeed();

    /**
     * Get maximum speed bot can reach, regardless of desired speed.
     * @type {function}
     * @returns {float}
     * @nodiscard
     */
    function GetSpeedLimit();

    /**
     * If delta Z is lower than this, we can step up the surface; otherwise we have to jump.
     * @type {function}
     * @returns {float}
     * @nodiscard
     */
    function GetStepHeight();

    /**
     * Return how long we've been stuck.
     * @type {function}
     * @returns {float}
     * @nodiscard
     */
    function GetStuckDuration();

    /**
     * Return Z component of unit normal of steepest traversable slope.
     * @type {function}
     * @returns {float}
     * @nodiscard
     */
    function GetTraversableSlopeLimit();

    /**
     * Returns time between updates.
     * @type {function}
     * @returns {float}
     * @nodiscard
     */
    function GetUpdateInterval();

    /**
     * Return current world space velocity.
     * @type {function}
     * @returns {Vector}
     * @nodiscard
     */
    function GetVelocity();

    /**
     * Get maximum walking speed.
     * @type {function}
     * @returns {float}
     * @nodiscard
     */
    function GetWalkSpeed();

    /**
     * Checks if there is a possible gap that will need to be jumped over.
     * @type {function}
     * @param {Vector} from
     * @param {Vector} to
     * @returns {float}
     * @nodiscard
     */
    function HasPotentialGap(from, to);

    /**
     * Return `true` if this bot can climb arbitrary geometry it encounters.
     * @type {function}
     * @returns {bool}
     * @nodiscard
     */
    function IsAbleToClimb();

    /**
     * Return `true` if this bot can jump across gaps in its path.
     * @type {function}
     * @returns {bool}
     * @nodiscard
     */
    function IsAbleToJumpAcrossGaps();

    /**
     * Return `true` if given area can be used for navigation.
     * @type {function}
     * @param {CBaseEntity} area
     * @returns {bool}
     * @nodiscard
     */
    function IsAreaTraversable(area);

    /**
     * Return `true` if we have tried to `Approach()` or `DriveTo()` very recently.
     * @type {function}
     * @returns {bool}
     * @nodiscard
     */
    function IsAttemptingToMove();

    /**
     * Is jumping in any form.
     * @type {function}
     * @returns {bool}
     * @nodiscard
     */
    function IsClimbingOrJumping();

    /**
     * Is climbing up to a high ledge.
     * @type {function}
     * @returns {bool}
     * @nodiscard
     */
    function IsClimbingUpToLedge();

    /**
     * Return `true` if the entity handle is traversable.
     * @type {function}
     * @param {CBaseEntity} entity
     * @param {bool} immediately
     * @returns {bool}
     * @nodiscard
     */
    function IsEntityTraversable(entity, immediately);

    /**
     * Return `true` if there is a gap at this position.
     * @type {function}
     * @param {Vector} pos
     * @param {Vector} forward
     * @returns {bool}
     * @nodiscard
     */
    function IsGap(pos, forward);

    /**
     * Is jumping across a gap to the far side.
     * @type {function}
     * @returns {bool}
     * @nodiscard
     */
    function IsJumpingAcrossGap();

    /**
     * Return `true` if standing on something.
     * @type {function}
     * @returns {bool}
     * @nodiscard
     */
    function IsOnGround();

    /**
     * Checks if this locomotor could potentially move along the line given.
     * @type {function}
     * @param {Vector} from
     * @param {Vector} to
     * @param {bool} immediately
     * @returns {float}
     * @nodiscard
     */
    function IsPotentiallyTraversable(from, to, immediately);

    /**
     * Is running?
     * @type {function}
     * @returns {bool}
     * @nodiscard
     */
    function IsRunning();

    /**
     * Is in the middle of a complex action that shouldn't be interrupted.
     * @type {function}
     * @returns {bool}
     * @nodiscard
     */
    function IsScrambling();

    /**
     * Return `true` if bot is stuck.
     * @type {function}
     * @returns {bool}
     * @nodiscard
     */
    function IsStuck();

    /**
     * Initiate a simple undirected jump in the air.
     * @type {function}
     */
    function Jump();

    /**
     * Initiate a jump across an empty volume of space to far side.
     * @type {function}
     * @param {Vector} goal_pos
     * @param {Vector} goal_forward
     */
    function JumpAcrossGap(goal_pos, goal_forward);

    /**
     * Manually run the OnLandOnGround callback.
     * @type {function}
     * @param {CBaseEntity} ground
     */
    function OnLandOnGround(ground);

    /**
     * Manually run the OnLeaveGround callback.
     * @type {function}
     * @param {CBaseEntity} ground
     */
    function OnLeaveGround(ground);

    /**
     * Resets motion, stuck state etc.
     * @type {function}
     */
    function Reset();

    /**
     * Set desired movement speed to running.
     * @type {function}
     */
    function Run();

    /**
     * Set desired speed for locomotor movement.
     * @type {function}
     * @param {float} speed
     */
    function SetDesiredSpeed(speed);

    /**
     * Set maximum speed bot can reach, regardless of desired speed.
     * @type {function}
     * @param {float} limit
     */
    function SetSpeedLimit(limit);

    /**
     * Set desired movement speed to stopped.
     * @type {function}
     */
    function Stop();

    /**
     * Set desired movement speed to walking.
     * @type {function}
     */
    function Walk();
}

/**
 * Squirrel equivalent of the C++ Vector class.
 * A three-dimensional vector with overloaded arithmetic operations for both Vectors and scalar values.
 * @type {class}
 */
class Vector {
    /**
     * Cartesian X axis.
     * @type {float}
     */
    x = null

    /**
     * Cartesian Y axis.
     * @type {float}
     */
    y = null

    /**
     * Cartesian Z axis.
     * @type {float}
     */
    z = null

    /**
     * Creates a new vector with the specified Cartesian coordinates.
     * @type {function}
     * @param {float} x Defaults to `0.0`
     * @param {float} y Defaults to `0.0`
     * @param {float} z Defaults to `0.0`
     * @nodiscard
     */
    constructor(x = 0.0, y = 0.0, z = 0.0);

    /**
     * Returns the sum of both classes's members.
     * @type {function}
     * @param {Vector|QAngle} other
     * @returns {Vector}
     * @nodiscard
     */
    function _add(other);

    /**
     * Returns the subtraction of both classes's members.
     * @type {function}
     * @param {Vector|QAngle} other
     * @returns {Vector}
     * @nodiscard
     */
    function _sub(other);

    /**
     * Returns the multiplication of a Vector against a scalar.
     * @type {function}
     * @param {float} other
     * @returns {Vector}
     * @nodiscard
     */
    function _mul(other);

    /**
     * The vector product of two vectors. Returns a vector orthogonal to the input vectors.
     * @type {function}
     * @param {Vector} factor
     * @returns {Vector}
     * @nodiscard
     */
    function Cross(factor);

    /**
     * The scalar product of two vectors.
     * @type {function}
     * @param {Vector} factor
     * @returns {float}
     * @nodiscard
     */
    function Dot(factor);

    /**
     * Magnitude of the vector.
     * @type {function}
     * @returns {float}
     * @nodiscard
     */
    function Length();

    /**
     * The magnitude of the vector squared.
     * @type {function}
     * @returns {float}
     * @nodiscard
     */
    function LengthSqr();

    /**
     * Returns the magnitude of the vector on the x-y plane.
     * @type {function}
     * @returns {float}
     * @nodiscard
     */
    function Length2D();

    /**
     * Returns the square of the magnitude of the vector on the x-y plane.
     * @type {function}
     * @returns {float}
     * @nodiscard
     */
    function Length2DSqr();

    /**
     * Normalizes the vector in place and returns its length.
     * @type {function}
     * @returns {float}
     */
    function Norm();

    /**
     * Scales the vector magnitude.
     * @type {function}
     * @param {float} factor
     * @returns {Vector}
     * @nodiscard
     */
    function Scale(factor);

    /**
     * Returns a string without separating commas.
     * @type {function}
     * @returns {string}
     * @nodiscard
     */
    function ToKVString();

    /**
     * Returns a human-readable string.
     * @type {function}
     * @returns {string}
     * @nodiscard
     */
    function tostring();
}

/**
 * Squirrel equivalent of the C++ QAngle class.
 * Represents a three-dimensional orientation as Euler angles.
 * @type {class}
 */
class QAngle {
    /**
     * Pitch in degrees.
     * @type {float}
     */
    x = null

    /**
     * Yaw in degrees.
     * @type {float}
     */
    y = null

    /**
     * Roll in degrees.
     * @type {float}
     */
    z = null

    /**
     * Creates a new QAngle.
     * @type {function}
     * @param {float} pitch Defaults to `0.0`
     * @param {float} yaw Defaults to `0.0`
     * @param {float} roll Defaults to `0.0`
     * @nodiscard
     */
    constructor(pitch = 0.0, yaw = 0.0, roll = 0.0);

    /**
     * Returns the sum of both classes's members.
     * @type {function}
     * @param {QAngle|Vector} other
     * @returns {QAngle}
     * @nodiscard
     */
    function _add(other);

    /**
     * Returns the subtraction of both classes's members.
     * @type {function}
     * @param {QAngle|Vector} other
     * @returns {QAngle}
     * @nodiscard
     */
    function _sub(other);

    /**
     * QAngle multiplied by a number.
     * @type {function}
     * @param {float} other
     * @returns {QAngle}
     * @nodiscard
     */
    function _mul(other);

    /**
     * @type {function}
     * @param {string|null} start
     * @returns {float}
     * @nodiscard
     */
    function _nexti(start);

    /**
     * Returns the Forward Vector of the angles.
     * @type {function}
     * @returns {Vector}
     * @nodiscard
     */
    function Forward();

    /**
     * Returns the **right** Vector of the angles.
     *
     * **Note**: Despite being named "Left", this actually returns the right vector.
     * @type {function}
     * @returns {Vector}
     * @nodiscard
     */
    function Left();

    /**
     * Returns the pitch angle in degrees.
     * @type {function}
     * @returns {float}
     * @nodiscard
     */
    function Pitch();

    /**
     * Returns the roll angle in degrees.
     * @type {function}
     * @returns {float}
     * @nodiscard
     */
    function Roll();

    /**
     * Returns a string with the values separated by one space.
     * @type {function}
     * @returns {string}
     * @nodiscard
     */
    function ToKVString();

    /**
     * Returns a quaternion representation of the orientation.
     * @type {function}
     * @returns {Quaternion}
     * @nodiscard
     */
    function ToQuat();

    /**
     * Returns the Up Vector of the angles.
     * @type {function}
     * @returns {Vector}
     * @nodiscard
     */
    function Up();

    /**
     * Returns the yaw angle in degrees.
     * @type {function}
     * @returns {float}
     * @nodiscard
     */
    function Yaw();
}

/**
 * @type {class}
 */
class Vector2D {
    /** @type {float} */
    x = null

    /** @type {float} */
    y = null

    /**
     * Creates a new 2-dimensional vector with the specified Cartesian coordinates.
     * @type {function}
     * @param {float} x Defaults to `0.0`
     * @param {float} y Defaults to `0.0`
     * @nodiscard
     */
    constructor(x = 0.0, y = 0.0);

    /**
     * Returns the sum of both classes's members.
     * @type {function}
     * @param {Vector2D} other
     * @returns {Vector2D}
     * @nodiscard
     */
    function _add(other);

    /**
     * Returns the subtraction of both classes's members.
     * @type {function}
     * @param {Vector2D} other
     * @returns {Vector2D}
     * @nodiscard
     */
    function _sub(other);

    /**
     * Returns the multiplication of a Vector against a scalar.
     * @type {function}
     * @param {float} other
     * @returns {Vector2D}
     * @nodiscard
     */
    function _mul(other);

    /**
     * The scalar product of two vectors.
     * @type {function}
     * @param {Vector2D} factor
     * @returns {float}
     * @nodiscard
     */
    function Dot(factor);

    /**
     * Magnitude of the vector.
     * @type {function}
     * @returns {float}
     * @nodiscard
     */
    function Length();

    /**
     * The magnitude of the vector squared.
     * @type {function}
     * @returns {float}
     * @nodiscard
     */
    function LengthSqr();

    /**
     * Normalizes the vector in place and returns its length.
     * @type {function}
     * @returns {float}
     */
    function Norm();

    /**
     * Returns a string without separating commas.
     * @type {function}
     * @returns {string}
     * @nodiscard
     */
    function ToKVString();
}

/**
 * @type {class}
 */
class Vector4D {
    /** @type {float} */
    x = null

    /** @type {float} */
    y = null

    /** @type {float} */
    z = null

    /** @type {float} */
    w = null

    /**
     * Creates a new 4-dimensional vector with the specified Cartesian coordinates.
     * @type {function}
     * @param {float} x Defaults to `0.0`
     * @param {float} y Defaults to `0.0`
     * @param {float} z Defaults to `0.0`
     * @param {float} w Defaults to `0.0`
     * @nodiscard
     */
    constructor(x = 0.0, y = 0.0, z = 0.0, w = 0.0);

    /**
     * Returns the sum of both classes's members.
     * @type {function}
     * @param {Vector4D} other
     * @returns {Vector4D}
     * @nodiscard
     */
    function _add(other);

    /**
     * Returns the subtraction of both classes's members.
     * @type {function}
     * @param {Vector4D} other
     * @returns {Vector4D}
     * @nodiscard
     */
    function _sub(other);

    /**
     * Returns the multiplication of a Vector against a scalar.
     * @type {function}
     * @param {float} other
     * @returns {Vector4D}
     * @nodiscard
     */
    function _mul(other);

    /**
     * The scalar product of two vectors.
     * @type {function}
     * @param {Vector4D} factor
     * @returns {float}
     * @nodiscard
     */
    function Dot(factor);

    /**
     * Magnitude of the vector.
     * @type {function}
     * @returns {float}
     * @nodiscard
     */
    function Length();

    /**
     * The magnitude of the vector squared.
     * @type {function}
     * @returns {float}
     * @nodiscard
     */
    function LengthSqr();

    /**
     * Normalizes the vector in place and returns its length.
     * @type {function}
     * @returns {float}
     */
    function Norm();

    /**
     * Returns a string without separating commas.
     * @type {function}
     * @returns {string}
     * @nodiscard
     */
    function ToKVString();
}

/**
 * Quaternion represents rotations in three-dimensional space.
 * @type {class}
 */
class Quaternion {
    /**
     * Vector component along the i axis.
     * @type {float}
     */
    x = null

    /**
     * Vector component along the j axis.
     * @type {float}
     */
    y = null

    /**
     * Vector component along the k axis.
     * @type {float}
     */
    z = null

    /**
     * Scalar part.
     * @type {float}
     */
    w = null

    /**
     * No parameters: creates a new identity quaternion `(0, 0, 0, 1)`.
     * Otherwise: creates a new quaternion of the form `w + xi + yj + zk`.
     * @type {function}
     * @param {float} x Defaults to `0.0`
     * @param {float} y Defaults to `0.0`
     * @param {float} z Defaults to `0.0`
     * @param {float} w Defaults to `0.0`
     * @nodiscard
     */
    constructor(x = 0.0, y = 0.0, z = 0.0, w = 0.0);

    /**
     * @type {function}
     * @param {Quaternion} other
     * @returns {Quaternion}
     * @nodiscard
     */
    function _add(other);

    /**
     * @type {function}
     * @param {Quaternion} other
     * @returns {Quaternion}
     * @nodiscard
     */
    function _sub(other);

    /**
     * @type {function}
     * @param {float} other
     * @returns {Quaternion}
     * @nodiscard
     */
    function _mul(other);

    /**
     * The 4D scalar product of two quaternions.
     * @type {function}
     * @param {Quaternion} factor
     * @returns {float}
     * @nodiscard
     */
    function Dot(factor);

    /**
     * Returns a quaternion with the complementary rotation.
     * @type {function}
     * @returns {Quaternion}
     * @nodiscard
     */
    function Invert();

    /**
     * Normalizes the quaternion.
     * @type {function}
     * @returns {float}
     * @nodiscard
     */
    function Norm();

    /**
     * Recomputes the quaternion from the supplied Euler angles.
     * @type {function}
     * @param {float} pitch
     * @param {float} yaw
     * @param {float} roll
     * @nodiscard
     */
    function SetPitchYawRoll(pitch, yaw, roll);

    /**
     * Returns a string with the values separated by one space.
     * @type {function}
     * @returns {string}
     * @nodiscard
     */
    function ToKVString();

    /**
     * Returns the angles resulting from the rotation.
     * @type {function}
     * @returns {QAngle}
     * @nodiscard
     */
    function ToQAngle();
}


/**
 * Sets a function in the entity's script to rerun by itself constantly.
 * Pass `null` as the function name to remove a think function.
 * The default think interval is 0.1s, unless overridden by returning a different time interval in seconds.
 * TF2 runs at 66 ticks per second, so the lowest possible interval is 0.015 seconds.
 * Return `-1` to think every tick.
 * The highest interval where all clients will interpolate entities is 0.05 (20 times per second).
 * @type {function}
 * @param {CBaseEntity} entity
 * @param {string|null} function_name
 */
function AddThinkToEnt(entity, function_name);

/**
 * Test value and if not `true`, throws exception, optionally with message.
 * @type {function}
 * @param {bool} value
 * @throws {string|null}
 * @param {string|null} optional_message Defaults to `null`
 */
function Assert(value, optional_message = null);

/**
 * Empties the tables of game event callback functions.
 * @type {function}
 * @deprecated Do NOT use this! It removes all events including those from other scripts.
 */
function ClearGameEventCallbacks();

/**
 * Create a prop.
 * @type {function}
 * @param {classname} classname
 * @param {Vector} origin
 * @param {string} model_name
 * @param {integer} activity
 * @returns {CBaseAnimating|null}
 */
function CreateProp(classname, origin, model_name, activity);

/**
 * Create a scene entity to play the specified scene. Can only be created during map initialization.
 * @type {function}
 * @param {string} scene
 * @returns {CBaseAnimating|null}
 */
function CreateSceneEntity(scene);

/**
 * The current level of the developer console variable.
 * @type {function}
 * @returns {integer}
 * @nodiscard
 */
function developer();

/**
 * Dispatches a one-off particle system.
 *
 * **Warning**: Does NOT work if called from a player think or `OnTakeDamage` caused by hitscan/melee.
 * @type {function}
 * @param {string} name
 * @param {Vector} origin
 * @param {Vector} direction
 */
function DispatchParticleEffect(name, origin, direction);

/**
 * @type {function}
 * @param {any} symbol_or_table
 * @param {any} item_if_symbol Defaults to `null`
 * @param {string|null} description_if_symbol Defaults to `null`
 */
function Document(symbol_or_table, item_if_symbol = null, description_if_symbol = null)

/**
 * Generate an entity I/O event.
 * @type {function}
 * @param {classname_search} target
 * @param {string} action
 * @param {string|null} value
 * @param {float} delay
 * @param {CBaseEntity|null} activator
 * @param {CBaseEntity|null} caller
 */
function DoEntFire(target, action, value, delay, activator, caller);

/**
 * Used internally by IncludeScript
 * @type {function}
 * @param {script} file
 * @param {table|class|instance|null} scope
 * @returns {bool}
 * @hide
 */
function DoIncludeScript(file, scope);

/**
 * Execute a script and put all its content for the argument passed to the scope parameter.
 * The file must have the `.nut` extension.
 * @type {function}
 * @param {script} file
 * @param {table|class|instance|null} scope Defaults to `null`
 * @returns {bool}
 */
function IncludeScript(file, scope = null);

/**
 * Play named sound on an entity using configurations similar to ambient_generic.
 * @type {function}
 * @param {string} sound_name
 * @param {float} volume
 * @param {integer} soundlevel
 * @param {integer} pitch
 * @param {CBaseEntity} entity
 */
function EmitAmbientSoundOn(sound_name, volume, soundlevel, pitch, entity);

/**
 * Stop named sound on an entity using configurations similar to ambient_generic.
 * @type {function}
 * @param {string} sound_name
 * @param {CBaseEntity} entity
 */
function StopAmbientSoundOn(sound_name, entity);

/**
 * Play a sound with extended parameters.
 *
 * See the [EmitSoundEx](https://developer.valvesoftware.com/wiki/Team_Fortress_2/Scripting/Script_Functions/EmitSoundEx) for more details.
 * @type {function}
 * @param {table} params
 * ## Keys:
 * ```sqDoc
 * sound_name: string
 * channel?: integer
 * volume?: float
 * sound_level?: integer
 * flags?: integer
 * pitch?: integer
 * special_dsp?: integer
 * origin?: Vector
 * delay?: float,
 * sound_time?: float
 * entity?: CBaseEntity|null
 * speaker_entity?: CBaseEntity|null
 * filter_type?: integer
 * filter_param?: integer
 * ```
 */
function EmitSoundEx(params);

/**
 * Play named sound on given entity. The sound must be precached first.
 *
 * **Warning**: Looping sounds will not stop on the entity when it's destroyed.
 * @type {function}
 * @param {string} sound_script
 * @param {CBaseEntity} entity
 */
function EmitSoundOn(sound_script, entity);

/**
 * Stop named sound on an entity.
 * @type {function}
 * @param {string} sound_script
 * @param {CBaseEntity} entity
 */
function StopSoundOn(sound_script, entity);

/**
 * Play named sound only on the client for the specified player.
 *
 * **Note**: Only supports soundscripts.
 * @type {function}
 * @param {string} sound_script
 * @param {CBaseEntity} player
 */
function EmitSoundOnClient(sound_script, player);

/**
 * Wrapper for `DoEntFire()` that sets activator to `null`. Negative delays are clamped to `0`.
 * @type {function}
 * @param {classname_search} target
 * @param {input} action
 * @param {string|null} value Defaults to `null`
 * @param {float} delay Defaults to `0.0`
 * @param {CBaseEntity|null} activator Defaults to `null`
 */
function EntFire(target, action, value = null, delay = 0.0, activator = null);

/**
 * Generate an entity I/O event by handle. Negative delays are clamped to `0`.
 *
 * **Note**: With `0` delay, processed at end of frame. Use `AcceptInput` for instant/synchronous I/O.
 * @type {function}
 * @param {CBaseEntity} entity
 * @param {input} action
 * @param {string|null} value
 * @param {float} delay
 * @param {CBaseEntity|null} activator
 * @param {CBaseEntity|null} caller
 */
function EntFireByHandle(entity, action, value, delay, activator, caller);


/**
 * Turn an entity index integer to an HScript representing that entity's script instance.
 * @type {function}
 * @param {integer} entindex
 * @returns {CBaseEntity|null}
 * @nodiscard
 */
function EntIndexToHScript(entindex);

/**
 * Reads a string from file located in the game's scriptdata folder.
 * Returns the string from the file, `null` if no file or file is greater than 16384 bytes.
 * @type {function}
 * @param {string} file
 * @returns {string|null}
 * @nodiscard
 */
function FileToString(file);

/**
 * Fire a game event to a listening callback function in script.
 *
 * **Note**: Does not fire an event that the game will pick up. Use `SendGlobalGameEvent` for real events.
 * @type {function}
 * @param {string} name
 * @param {table} params
 * @returns {bool}
 */
function FireGameEvent(name, params);

/**
 * Fire a script hook to a listening callback function in script.
 * @type {function}
 * @param {string} name
 * @param {table} params
 * @returns {bool}
 */
function FireScriptHook(name, params);

/**
 * Get the time spent on the server in the last frame. Usually `0.015` (default tickrate).
 * @type {function}
 * @returns {float}
 * @nodiscard
 */
function FrameTime();

/**
 * Gets the level of 'developer'.
 * @type {function}
 * @returns {integer}
 * @nodiscard
 */
function GetDeveloperLevel();

/**
 * Returns the engines current frame count.
 * @type {function}
 * @returns {integer}
 * @nodiscard
 */
function GetFrameCount();

/**
 * Returns a string that describes the passed in function's signature.
 * @type {function}
 * @param {function} func
 * @param {string} prefix
 * @returns {string|null}
 * @nodiscard
 */
function GetFunctionSignature(func, prefix);

/**
 * Get the local player on a listen server.
 * @type {function}
 * @returns {CTFPlayer|null} `null` on dedicated servers.
 * @nodiscard
 */
function GetListenServerHost();

/**
 * Get the name of the map without extension.
 * @type {function}
 * @returns {string}
 * @nodiscard
 */
function GetMapName();

/**
 * Returns the index of the named model.
 * @type {function}
 * @param {string} model_name
 * @returns {integer} `-1` if not loaded.
 * @nodiscard
 */
function GetModelIndex(model_name);

/**
 * Returns the angular velocity of the entity
 * @type {function}
 * @param {CBaseEntity} entity
 * @returns {Vector}
 * @nodiscard
 * @deprecated Use the `GetPhysAngularVelocity` method on the entity instead.
 */
function GetPhysAngularVelocity(entity);

/**
 * Returns the velocity of the entity
 * @type {function}
 * @param {CBaseEntity} entity
 * @returns {Vector}
 * @nodiscard
 * @deprecated Use the `GetPhysVelocity` method on the entity instead.
 */
function GetPhysVelocity(entity);

/**
 * Given a user id, return the entity, or `null`.
 * @type {function}
 * @param {integer} userid
 * @returns {CTFPlayer|null}
 * @nodiscard
 */
function GetPlayerFromUserID(userid);

/**
 * Returns float duration of the sound.
 *
 * **Warning**: Does not work on dedicated servers.
 * @type {function}
 * @param {string} sound_name
 * @param {string|null} actor_model_name
 * @returns {float}
 * @nodiscard
 */
function GetSoundDuration(sound_name, actor_model_name);

/**
 * Returns `true` if this server is a dedicated server.
 * @type {function}
 * @returns {bool}
 * @nodiscard
 */
function IsDedicatedServer();

/**
 * Checks if the `model_name` is precached.
 * @type {function}
 * @param {string} model_name
 * @returns {bool}
 * @nodiscard
 */
function IsModelPrecached(model_name);

/**
 * Checks if the `sound_name` is precached.
 * @type {function}
 * @param {string} sound_name
 * @returns {bool}
 * @nodiscard
 */
function IsSoundPrecached(sound_name);

/**
 * Is this player/entity a puppet or AI bot.
 * @type {function}
 * @param {CTFPlayer} player
 * @returns {bool}
 * @nodiscard
 */
function IsPlayerABot(player);

/**
 * Fills out a table with the local time.
 *
 * **Warning**: The month will be 1-12 rather than 0-11.
 * @type {function}
 * @param {table} result
 */
function LocalTime(result);

/**
 * Get the current number of max clients set by the maxplayers command.
 * @type {function}
 * @returns {float}
 * @nodiscard
 */
function MaxClients();

/**
 * Get a script handle of a player using the player index.
 * @type {function}
 * @param {integer} index
 * @returns {CTFPlayer|null}
 * @nodiscard
 */
function PlayerInstanceFromIndex(index);

/**
 * Precache an entity from KeyValues in a table.
 * @type {function}
 * @param {table} keyvalues
 * @returns {bool}
 */
function PrecacheEntityFromTable(keyvalues);

/**
 * Precache a studio model or sprite model and return model index.
 * @type {function}
 * @param {string} model_name
 * @returns {integer}
 */
function PrecacheModel(model_name);

/**
 * Precache a soundscript or raw WAV/MP3 sound.
 * @type {function}
 * @param {string} sound_name
 * @returns {bool}
 */
function PrecacheScriptSound(sound_name);

/**
 * Precache a raw WAV/MP3 sound.
 * @type {function}
 * @param {string} sound_name
 * @returns {bool}
 */
function PrecacheSound(sound_name);

/**
 * Generate a random floating-point number within a range, inclusive.
 * @type {function}
 * @param {float} min
 * @param {float} max
 * @returns {float}
 * @nodiscard
 */
function RandomFloat(min, max);

/**
 * Generate a random integer within a range, inclusive.
 * @type {function}
 * @param {integer} min
 * @param {integer} max
 * @returns {integer}
 * @nodiscard
 */
function RandomInt(min, max);

/**
 * Register as a listener for a game event from script.
 * @type {function}
 * @param {string} event_name
 */
function RegisterScriptGameEventListener(event_name);

/**
 * Register as a listener for a script hook from script.
 * @type {function}
 * @param {string} name
 */
function RegisterScriptHookListener(name);

/**
 * Rotate a QAngle by another QAngle.
 * @type {function}
 * @param {QAngle} initial
 * @param {QAngle} rotation
 * @returns {QAngle}
 * @nodiscard
 */
function RotateOrientation(initial, rotation);

/**
 * Rotate the input Vector around an origin.
 * @type {function}
 * @param {Vector} origin
 * @param {QAngle} rotation
 * @param {Vector} input
 * @returns {Vector}
 * @nodiscard
 */
function RotatePosition(origin, rotation, input);

/**
 * Start a customisable screenfade. If no player is specified, applies to all players.
 * @type {function}
 * @param {CTFPlayer} player
 * @param {integer} red
 * @param {integer} green
 * @param {integer} blue
 * @param {integer} alpha
 * @param {float} fade_time
 * @param {float} fade_hold
 * @param {integer} flags See [Constants.FFADE](https://developer.valvesoftware.com/wiki/Team_Fortress_2/Scripting/Script_Functions/Constants#FFADE)
 */
function ScreenFade(player, red, green, blue, alpha, fade_time, fade_hold, flags);

/**
 * Start a customisable screenshake.
 * @type {function}
 * @param {Vector} center
 * @param {float} amplitude
 * @param {float} frequency
 * @param {float} duration
 * @param {float} radius
 * @param {integer} command See [Constants.SHAKE_COMMAND](https://developer.valvesoftware.com/wiki/Team_Fortress_2/Scripting/Script_Functions/Constants#SHAKE_COMMAND)
 *                          (`0`=start, `1`=stop)
 * @param {bool} air_shake
 */
function ScreenShake(center, amplitude, frequency, duration, radius, command, air_shake);

/**
 * Returns whether script hooks are currently enabled.
 * @type {function}
 * @returns {bool}
 * @nodiscard
 */
function ScriptHooksEnabled();

/**
 * Sends a real game event to everything.
 * @type {function}
 * @param {string} event_name
 * @param {table} params
 * @returns {bool}
 */
function SendGlobalGameEvent(event_name, params);

/**
 * Issues a command to the local client. Does nothing on dedicated servers.
 * @type {function}
 * @param {string} command
 */
function SendToConsole(command);

/**
 * Issues a command to the server, as if typed in the console.
 * @type {function}
 * @param {string} command
 */
function SendToServerConsole(command);

/**
 * Copy of SendToServerConsole with another name for compatibility.
 * @type {function}
 * @param {string} command
 */
function SendToConsoleServer(command);

/**
 * Sets a `USERINFO` client ConVar for a fakeclient.
 * @type {function}
 * @param {CTFBot} bot
 * @param {client_convar} cvar
 * @param {string} value
 */
function SetFakeClientConVarValue(bot, cvar, value);

/**
 * Sets the current skybox texture. The path is relative to `"materials/skybox/"`.
 * @type {function}
 * @param {string} texture
 */
function SetSkyboxTexture(texture);

/**
 * Spawn entity from KeyValues in table.
 * @type {function}
 * @param {classname} name
 * @param {table} keyvalues
 * @returns {CBaseEntity|null}
 */
function SpawnEntityFromTable(name, keyvalues);

/**
 * Hierarchically spawn an entity group from a set of spawn tables.
 * @type {function}
 * @param {table} groups
 * @returns {bool}
 */
function SpawnEntityGroupFromTable(groups);

/**
 * Stores a string as a file, located in the game's scriptdata folder.
 *
 * **Warning**: Performance varies by hardware; only call at checkpoints.
 * @type {function}
 * @param {string} file
 * @param {string} content
 */
function StringToFile(file, content);

/**
 * Get the current time since map load in seconds.
 * @type {function}
 * @returns {float}
 * @nodiscard
 */
function Time();

/**
 * Trace a ray. Return fraction along line that hits world or models.
 * @type {function}
 * @param {Vector} start
 * @param {Vector} end
 * @param {CBaseEntity|null} ignore
 * @returns {float}
 */
function TraceLine(start, end, ignore);

/**
 * Different version of `TraceLine` that also hits players and NPCs.
 * @type {function}
 * @param {Vector} start
 * @param {Vector} end
 * @param {CBaseEntity|null} ignore
 * @returns {float}
 */
function TraceLinePlayersIncluded(start, end, ignore);

/**
 * Extended version of `TraceLine`. The passed in table requires to have parameters and will be modified to contain new ones.
 *
 * See [TraceLineEx](https://developer.valvesoftware.com/wiki/Team_Fortress_2/Scripting/Script_Functions/TraceLineEx) for more details
 *
 * **Warning**: Setting any input parameters which expect an instance to a primitive type will crash the server.
 * # Input table
 * ```sqDoc
 * start: Vector
 * end: Vector
 * mask: integer
 * ignore: CBaseEntity
 * ```
 * # Output table
 * ```sqDoc
 * pos: Vector
 * fraction: float
 * hit: bool
 * enthit?: CBaseEntity
 * startsolid?: bool
 * allsolid?: bool
 * startpos: Vector
 * endpos: Vector
 * plane_normal?: Vector
 * plane_dist?: float
 * surface_name?: string
 * surface_flags?: integer
 * surface_props?: integer
 * ```
 * @type {function}
 * @param {table} params
 * @returns {bool} `false` if the user didn't specify a valid `start` or `end`, `true` otherwise.
 *                 You don't need to check this return usually.
 */
function TraceLineEx(params);

/**
 * Trace a box (AABB). The passed in table requires to have parameters and will be modified to contain new ones.
 *
 * See [TraceHull](https://developer.valvesoftware.com/wiki/Team_Fortress_2/Scripting/Script_Functions/TraceHull) for more details
 *
 * **Warning**: Setting any input parameters which expect an instance to a primitive type will crash the server.
 * # Input table
 * ```sqDoc
 * start: Vector
 * end: Vector
 * hullmin: Vector
 * hullmax: Vector
 * mask: integer
 * ignore: CBaseEntity
 * ```
 * # Output table
 * ```sqDoc
 * pos: Vector
 * fraction: float
 * hit: bool
 * enthit?: CBaseEntity
 * startsolid?: bool
 * allsolid?: bool
 * startpos: Vector
 * endpos: Vector
 * plane_normal?: Vector
 * plane_dist?: float
 * surface_name?: string
 * surface_flags?: integer
 * surface_props?: integer
 * ```
 * @type {function}
 * @param {table} params
 * @returns {bool} `false` if the user didn't specify a valid `start`, `end`, `hullmin` or `hullmax`, `true` otherwise.
 *                 You don't need to check this return usually.
 */
function TraceHull(params);

/**
 * Generate a string guaranteed to be unique across the life of the script VM.
 * @type {function}
 * @param {string} suffix Defaults to `""`
 * @returns {string}
 * @nodiscard
 */
function UniqueString(suffix = "");

/**
 * Internal function called by `UniqueString`
 * @type {function}
 * @param {string|null} suffix
 * @returns {string}
 * @nodiscard
 * @hide
 */
function DoUniqueString(suffix);

/**
 * Wrapper that registers callbacks for `OnGameEvent_x` and `OnScriptEvent_` functions.
 * @type {function}
 * @param {table} scope
 */
function __CollectGameEventCallbacks(scope);

// ============================================================
// GLOBAL FUNCTIONS - Team Fortress 2
// ============================================================

/**
 * @type {function}
 * @returns {bool}
 * @nodiscard
 */
function AllowThirdPersonCamera();

/**
 * @type {function}
 * @returns {bool}
 * @nodiscard
 */
function ArePlayersInHell();

/**
 * May a flag be captured?
 * @type {function}
 * @returns {bool}
 * @nodiscard
 */
function FlagsMayBeCapped();

/**
 * Whether to force on MvM-styled upgrades on/off.
 * @type {function}
 * @param {integer} state `0`=default, `1`=force off, `2`=force on
 */
function ForceEnableUpgrades(state);

/**
 * Forces payload pushing logic.
 * @type {function}
 * @param {integer} state `0`=default, `1`=force off, `2`=force on.
 */
function ForceEscortPushLogic(state);

/**
 * Does the current gamemode have currency?
 * @type {function}
 * @returns {bool}
 * @nodiscard
 */
function GameModeUsesCurrency();

/**
 * Does the current gamemode have minibosses?
 * @type {function}
 * @returns {bool}
 * @nodiscard
 */
function GameModeUsesMiniBosses();

/**
 * Does the current gamemode have upgrades?
 * @type {function}
 * @returns {bool}
 * @nodiscard
 */
function GameModeUsesUpgrades();

/**
 * Get class limit for class.
 * @type {function}
 * @param {integer} class_number See [Constants.ETFClass](https://developer.valvesoftware.com/wiki/Team_Fortress_2/Scripting/Script_Functions/Constants#ETFClass)
 * @returns {integer}
 * @nodiscard
 */
function GetClassLimit(class_number);

/**
 * @type {function}
 * @returns {float}
 * @nodiscard
 */
function GetGravityMultiplier();

/**
 * @type {function}
 * @returns {bool}
 * @nodiscard
 */
function GetMannVsMachineAlarmStatus();

/**
 * @type {function}
 * @returns {bool}
 * @nodiscard
 */
function GetOvertimeAllowedForCTF();

/**
 * Get current round state.
 * @type {function}
 * @returns {integer} See [Constants.ERoundState](https://developer.valvesoftware.com/wiki/Team_Fortress_2/Scripting/Script_Functions/Constants#ERoundState)
 * @nodiscard
 */
function GetRoundState();

/**
 * Get the current stopwatch state.
 * @type {function}
 * @returns {integer} See [Constants.EStopwatchState](https://developer.valvesoftware.com/wiki/Team_Fortress_2/Scripting/Script_Functions/Constants#EStopwatchState)
 * @nodiscard
 */
function GetStopWatchState();

/**
 * Who won!
 * @type {function}
 * @returns {integer}
 * @nodiscard
 */
function GetWinningTeam();

/**
 * @type {function}
 * @returns {bool}
 * @nodiscard
 */
function HaveStopWatchWinner();

/**
 * Are we in the pre-match/setup state?
 * @type {function}
 * @returns {bool}
 * @nodiscard
 */
function InMatchStartCountdown();

/**
 * Currently in overtime?
 * @type {function}
 * @returns {bool}
 * @nodiscard
 */
function InOvertime();

/**
 * @type {function}
 * @returns {bool}
 * @nodiscard
 */
function IsAttackDefenseMode();

/**
 * Are we in birthday mode?
 * @type {function}
 * @returns {bool}
 * @nodiscard
 */
function IsBirthday();

/**
 * Playing competitive?
 * @type {function}
 * @returns {bool}
 * @nodiscard
 */
function IsCompetitiveMode();

/**
 * The absence of arena, mvm, tournament mode, etc.
 * @type {function}
 * @returns {bool}
 * @nodiscard
 */
function IsDefaultGameMode();

/**
 * Is the given holiday active?
 * @type {function}
 * @param {integer} holiday See [Constants.EHoliday](https://developer.valvesoftware.com/wiki/Team_Fortress_2/Scripting/Script_Functions/Constants#EHoliday)
 * @returns {bool}
 * @nodiscard
 */
function IsHolidayActive(holiday);

/**
 * Playing a holiday map?
 * @type {function}
 * @param {integer} holiday See [Constants.EHoliday](https://developer.valvesoftware.com/wiki/Team_Fortress_2/Scripting/Script_Functions/Constants#EHoliday)
 * @returns {bool}
 * @nodiscard
 */
function IsHolidayMap(holiday);

/**
 * Playing arena mode?
 * @type {function}
 * @returns {bool}
 * @nodiscard
 */
function IsInArenaMode();

/**
 * Playing king of the hill mode?
 * @type {function}
 * @returns {bool}
 * @nodiscard
 */
function IsInKothMode();

/**
 * Playing medieval mode?
 * @type {function}
 * @returns {bool}
 * @nodiscard
 */
function IsInMedievalMode();

/**
 * Are we waiting for some stragglers?
 * @type {function}
 * @returns {bool}
 * @nodiscard
 */
function IsInWaitingForPlayers();

/**
 * Playing MvM?
 * @type {function}
 * @returns {bool}
 * @nodiscard
 */
function IsMannVsMachineMode();

/**
 * Are players allowed to refund their upgrades?
 * @type {function}
 * @returns {bool}
 * @nodiscard
 */
function IsMannVsMachineRespecEnabled();

/**
 * Playing casual?
 * @type {function}
 * @returns {bool}
 * @nodiscard
 */
function IsMatchTypeCasual();

/**
 * Playing competitive?
 * @type {function}
 * @returns {bool}
 * @nodiscard
 */
function IsMatchTypeCompetitive();

/**
 * No ball games.
 * @type {function}
 * @returns {bool}
 * @nodiscard
 */
function IsPasstimeMode();

/**
 * Playing powerup mode?
 * @type {function}
 * @returns {bool}
 * @nodiscard
 */
function IsPowerupMode();

/**
 * @type {function}
 * @returns {bool}
 * @nodiscard
 */
function IsPVEModeActive();

/**
 * If an engineer places a building, will it immediately upgrade?
 * @type {function}
 * @returns {bool}
 * @nodiscard
 */
function IsQuickBuildTime();

/**
 * @type {function}
 * @returns {bool}
 * @nodiscard
 */
function IsTruceActive();

/**
 * @type {function}
 * @returns {bool}
 * @nodiscard
 */
function IsUsingGrapplingHook();

/**
 * @type {function}
 * @returns {bool}
 * @nodiscard
 */
function IsUsingSpells();

/**
 * @type {function}
 * @returns {bool}
 * @nodiscard
 */
function MapHasMatchSummaryStage();

/**
 * @type {function}
 * @returns {bool}
 * @nodiscard
 */
function MatchmakingShouldUseStopwatchMode();

/**
 * @type {function}
 * @param {integer} team See [Constants.ETFTeam](https://developer.valvesoftware.com/wiki/Team_Fortress_2/Scripting/Script_Functions/Constants#ETFTeam)
 * @returns {bool}
 * @nodiscard
 */
function PlayerReadyStatus_ArePlayersOnTeamReady(team);

/**
 * @type {function}
 * @returns {bool}
 * @nodiscard
 */
function PlayerReadyStatus_HaveMinPlayersToEnable();

/**
 * @type {function}
 */
function PlayerReadyStatus_ResetState();

/**
 * @type {function}
 * @returns {bool}
 * @nodiscard
 */
function PlayersAreOnMatchSummaryStage();

/**
 * Are points able to be captured?
 * @type {function}
 * @returns {bool}
 * @nodiscard
 */
function PointsMayBeCaptured();

/**
 * @type {function}
 * @param {float} multiplier
 */
function SetGravityMultiplier(multiplier);

/**
 * @type {function}
 * @param {bool} status
 */
function SetMannVsMachineAlarmStatus(status);

/**
 * @type {function}
 * @param {bool} state
 */
function SetOvertimeAllowedForCTF(state);

/**
 * @type {function}
 * @param {bool} state
 */
function SetPlayersInHell(state);

/**
 * @type {function}
 * @param {bool} state
 */
function SetUsingSpells(state);

/**
 * @type {function}
 * @returns {bool}
 * @nodiscard
 */
function UsePlayerReadyStatusMode();

// ============================================================
// GLOBAL FUNCTIONS - Printing and Drawing
// ============================================================

/**
 * Print a client message. Pass `null` instead of a valid player to send to all clients.
 * When printing to chat (`HUD_PRINTTALK`), use `\x07RRGGBB` for custom colors.
 * @type {function}
 * @param {CTFPlayer|null} player
 * @param {integer} destination See [Constants.EHudNotify](https://developer.valvesoftware.com/wiki/Team_Fortress_2/Scripting/Script_Functions/Constants#EHudNotify)
 * @param {string} message
 */
function ClientPrint(player, destination, message);

/**
 * Draw a debug overlay box.
 *
 * **Warning**: Requires developer cvar to be enabled.
 * @type {function}
 * @param {Vector} origin
 * @param {Vector} min
 * @param {Vector} max
 * @param {integer} r
 * @param {integer} g
 * @param {integer} b
 * @param {integer} alpha
 * @param {float} duration
 */
function DebugDrawBox(origin, min, max, r, g, b, alpha, duration);

/**
 * Draw a debug oriented box.
 * @type {function}
 * @param {Vector} origin
 * @param {Vector} min
 * @param {Vector} max
 * @param {QAngle} direction
 * @param {Vector} rgb
 * @param {integer} alpha
 * @param {float} duration
 */
function DebugDrawBoxAngles(origin, min, max, direction, rgb, alpha, duration);

/**
 * Draw a debug forward box.
 * @type {function}
 * @param {Vector} center
 * @param {Vector} min
 * @param {Vector} max
 * @param {Vector} forward
 * @param {Vector} rgb
 * @param {float} alpha
 * @param {float} duration
 */
function DebugDrawBoxDirection(center, min, max, forward, rgb, alpha, duration);

/**
 * Draw a debug circle.
 * @type {function}
 * @param {Vector} center
 * @param {Vector} rgb
 * @param {float} alpha
 * @param {float} radius
 * @param {bool} ztest
 * @param {float} duration
 */
function DebugDrawCircle(center, rgb, alpha, radius, ztest, duration);

/**
 * Try to clear all the debug overlay info.
 * @type {function}
 */
function DebugDrawClear();

/**
 * Draw a debug overlay line.
 * @type {function}
 * @param {Vector} start
 * @param {Vector} end
 * @param {integer} red
 * @param {integer} green
 * @param {integer} blue
 * @param {bool} z_test
 * @param {float} time
 */
function DebugDrawLine(start, end, red, green, blue, z_test, time);

/**
 * Draw a debug line using color vec.
 * @type {function}
 * @param {Vector} start
 * @param {Vector} end
 * @param {Vector} rgb
 * @param {bool} ztest
 * @param {float} duration
 */
function DebugDrawLine_vCol(start, end, rgb, ztest, duration);

/**
 * Draw text with a line offset.
 * @type {function}
 * @param {float} x
 * @param {float} y
 * @param {integer} line_offset
 * @param {string} text
 * @param {integer} r
 * @param {integer} g
 * @param {integer} b
 * @param {integer} a
 * @param {float} duration
 */
function DebugDrawScreenTextLine(x, y, line_offset, text, r, g, b, a, duration);

/**
 * Draw text on the screen, starting on the position of origin.
 * @type {function}
 * @param {Vector} origin
 * @param {string} text
 * @param {bool} use_view_check
 * @param {float} duration
 */
function DebugDrawText(origin, text, use_view_check, duration);

/**
 * Dumps a scope's contents and expands all tables and arrays.
 * @type {function}
 * @param {integer} indentation
 * @param {table} scope
 */
function __DumpScope(indentation, scope);

/**
 * Dumps information about a class or instance.
 * @type {function}
 * @param {any} object
 */
function DumpObject(object);

/**
 * Prints message to console without any line feed after.
 * @type {function}
 * @param {any} message
 */
function Msg(message);

/**
 * Prints message to console with C style formatting. Line feed not included.
 * @type {function}
 * @param {string} format
 * @varargs {any}
 */
function printf(format, ...);

/**
 * Prints message to console with a line feed after.
 * @type {function}
 * @param {any} message
 */
function printl(message);

/**
 * Identical to print.
 * @type {function}
 * @param {any} message
 */
function realPrint(message);

/**
 * Have the specified player send a message to chat.
 * @type {function}
 * @param {CTFPlayer} player
 * @param {string} message
 * @param {bool} team_only
 */
function Say(player, message, team_only);

/**
 * Displays a HUD message defined in scripts/titles.txt to all clients.
 * @type {function}
 * @param {string} message
 */
function ShowMessage(message);


// ============================================================
// GLOBAL INSTANCES
// ============================================================

/**
 * Provides an interface to read and change the values of console variables.
 * @type {Convars}
 * @const
 */
Convars <- Convars()

/**
 * Provides access to currently spawned entities.
 * @type {CEntities}
 * @const
 */
Entities <- CEntities()

/**
 * Allows manipulation of entity output data.
 * @type {CScriptEntityOutputs}
 * @const
 */
EntityOutputs <- CScriptEntityOutputs()

/**
 * Provides access to the maps NavMesh and NavAreas.
 * @type {CNavMesh}
 * @const
 */
NavMesh <- CNavMesh()

/**
 * Allows reading and updating the network properties of an entity.
 * @type {CNetPropManager}
 * @const
 */
NetProps <- CNetPropManager()

/**
 * Tracks if any player is using voice and for how long.
 * @type {CPlayerVoiceListener}
 * @const
 */
PlayerVoiceListener <- CPlayerVoiceListener()

/**
 * Contains the printed strings from the script_help command.
 * @type {table}
 */
Documentation <- {}

/**
 * Table of registered game event callbacks.
 * @type {table}
 */
GameEventCallbacks <- {}

/**
 * Table of registered game event callbacks.
 * @type {integer}
 */
print_indent <- 0

/**
 * @type {table}
 */
PublishedHelp <- {}

/**
 * Table of registered script event callbacks.
 * @type {table}
 */
ScriptEventCallbacks <- {}

/**
 * Table of registered script hook callbacks.
 * @type {table}
 */
ScriptHookCallbacks <- {}

/**
 * Enumerations for various function arguments or netprops.
 * @type {table}
 */
Constants <- {
	EBotType = {
		TF_BOT_TYPE = 1337
	}
	ECollisionGroup = {
		COLLISION_GROUP_NONE = 0
		COLLISION_GROUP_DEBRIS = 1
		COLLISION_GROUP_DEBRIS_TRIGGER = 2
		COLLISION_GROUP_INTERACTIVE_DEBRIS = 3
		COLLISION_GROUP_INTERACTIVE = 4
		COLLISION_GROUP_PLAYER = 5
		COLLISION_GROUP_BREAKABLE_GLASS = 6
		COLLISION_GROUP_VEHICLE = 7
		COLLISION_GROUP_PLAYER_MOVEMENT = 8
		COLLISION_GROUP_NPC = 9
		COLLISION_GROUP_IN_VEHICLE = 10
		COLLISION_GROUP_WEAPON = 11
		COLLISION_GROUP_VEHICLE_CLIP = 12
		COLLISION_GROUP_PROJECTILE = 13
		COLLISION_GROUP_DOOR_BLOCKER = 14
		COLLISION_GROUP_PASSABLE_DOOR = 15
		COLLISION_GROUP_DISSOLVING = 16
		COLLISION_GROUP_PUSHAWAY = 17
		COLLISION_GROUP_NPC_ACTOR = 18
		COLLISION_GROUP_NPC_SCRIPTED = 19
		LAST_SHARED_COLLISION_GROUP = 20
	}
	ECritType = {
		CRIT_NONE = 0
		CRIT_MINI = 1
		CRIT_FULL = 2
	}
	EHitGroup = {
		HITGROUP_GENERIC = null
		HITGROUP_HEAD = 1
		HITGROUP_CHEST = 2
		HITGROUP_STOMACH = 3
		HITGROUP_LEFTARM = 4
		HITGROUP_RIGHTARM = 5
		HITGROUP_LEFTLEG = 6
		HITGROUP_RIGHTLEG = 7
		HITGROUP_GEAR = 10
	}
	EHoliday = {
		kHoliday_None = 0
		kHoliday_TFBirthday = 1
		kHoliday_Halloween = 2
		kHoliday_Christmas = 3
		kHoliday_CommunityUpdate = 4
		kHoliday_EOTL = 5
		kHoliday_Valentines = 6
		kHoliday_MeetThePyro = 7
		kHoliday_FullMoon = 8
		kHoliday_HalloweenOrFullMoon = 9
		kHoliday_HalloweenOrFullMoonOrValentines = 10
		kHoliday_AprilFools = 11
		kHoliday_Soldier = 12
		kHoliday_Summer = 13
		kHolidayCount = 14
	}
	EHudNotify = {
		HUD_PRINTNOTIFY = 1
		HUD_PRINTCONSOLE = 2
		HUD_PRINTTALK = 3
		HUD_PRINTCENTER = 4
	}
	EMoveCollide = {
		MOVECOLLIDE_DEFAULT = 0
		MOVECOLLIDE_FLY_BOUNCE = 1
		MOVECOLLIDE_FLY_CUSTOM = 2
		MOVECOLLIDE_FLY_SLIDE = 3
		MOVECOLLIDE_MAX_BITS = 3
		MOVECOLLIDE_COUNT = 4
	}
	EMoveType = {
		MOVETYPE_NONE = 0
		MOVETYPE_ISOMETRIC = 1
		MOVETYPE_WALK = 2
		MOVETYPE_STEP = 3
		MOVETYPE_FLY = 4
		MOVETYPE_FLYGRAVITY = 5
		MOVETYPE_VPHYSICS = 6
		MOVETYPE_PUSH = 7
		MOVETYPE_NOCLIP = 8
		MOVETYPE_LADDER = 9
		MOVETYPE_OBSERVER = 10
		MOVETYPE_CUSTOM = 11
		MOVETYPE_LAST = 11
	}
	ENavCornerType = {
		NORTH_WEST = 0
		NORTH_EAST = 1
		SOUTH_EAST = 2
		SOUTH_WEST = 3
		NUM_CORNERS = 4
	}
	ENavDirType = {
		NORTH = 0
		EAST = 1
		SOUTH = 2
		WEST = 3
		NUM_DIRECTIONS = 4
	}
	ENavRelativeDirType = {
		FORWARD = 0
		RIGHT = 1
		BACKWARD = 2
		LEFT = 3
		UP = 4
		DOWN = 5
		NUM_RELATIVE_DIRECTIONS = 6
	}
	ENavTraverseType = {
		GO_NORTH = 0
		GO_EAST = 1
		GO_SOUTH = 2
		GO_WEST = 3
		GO_LADDER_UP = 4
		GO_LADDER_DOWN = 5
		GO_JUMP = 6
		GO_ELEVATOR_UP = 7
		GO_ELEVATOR_DOWN = 8
		NUM_TRAVERSE_TYPES = 9
	}
	ERenderFx = {
		kRenderFxNone = 0
		kRenderFxPulseSlow = 1
		kRenderFxPulseFast = 2
		kRenderFxPulseSlowWide = 3
		kRenderFxPulseFastWide = 4
		kRenderFxFadeSlow = 5
		kRenderFxFadeFast = 6
		kRenderFxSolidSlow = 7
		kRenderFxSolidFast = 8
		kRenderFxStrobeSlow = 9
		kRenderFxStrobeFast = 10
		kRenderFxStrobeFaster = 11
		kRenderFxFlickerSlow = 12
		kRenderFxFlickerFast = 13
		kRenderFxNoDissipation = 14
		kRenderFxDistort = 15
		kRenderFxHologram = 16
		kRenderFxExplode = 17
		kRenderFxGlowShell = 18
		kRenderFxClampMinScale = 19
		kRenderFxEnvRain = 20
		kRenderFxEnvSnow = 21
		kRenderFxSpotlight = 22
		kRenderFxRagdoll = 23
		kRenderFxPulseFastWider = 24
		kRenderFxMax = 25
	}
	ERenderMode = {
		kRenderNormal = 0
		kRenderTransColor = 1
		kRenderTransTexture = 2
		kRenderGlow = 3
		kRenderTransAlpha = 4
		kRenderTransAdd = 5
		kRenderEnvironmental = 6
		kRenderTransAddFrameBlend = 7
		kRenderTransAlphaAdd = 8
		kRenderWorldGlow = 9
		kRenderNone = 10
		kRenderModeCount = 11
	}
	ERoundState = {
		GR_STATE_INIT = 0
		GR_STATE_PREGAME = 1
		GR_STATE_STARTGAME = 2
		GR_STATE_PREROUND = 3
		GR_STATE_RND_RUNNING = 4
		GR_STATE_TEAM_WIN = 5
		GR_STATE_RESTART = 6
		GR_STATE_STALEMATE = 7
		GR_STATE_GAME_OVER = 8
		// GR_STATE_BONUS = 9
		// GR_STATE_BETWEEN_RNDS = 10
		GR_NUM_ROUND_STATES = 11
	}
	EScriptRecipientFilter = {
		RECIPIENT_FILTER_DEFAULT = 0
		RECIPIENT_FILTER_PAS_ATTENUATION = 1
		RECIPIENT_FILTER_PAS = 2
		RECIPIENT_FILTER_PVS = 3
		RECIPIENT_FILTER_SINGLE_PLAYER = 4
		RECIPIENT_FILTER_GLOBAL = 5
		RECIPIENT_FILTER_TEAM = 6
	}
	ESolidType = {
		SOLID_NONE = 0
		SOLID_BSP = 1
		SOLID_BBOX = 2
		SOLID_OBB = 3
		SOLID_OBB_YAW = 4
		SOLID_CUSTOM = 5
		SOLID_VPHYSICS = 6
		SOLID_LAST = 7
	}
	ESpectatorMode = {
		OBS_MODE_NONE = 0
		OBS_MODE_DEATHCAM = 1
		OBS_MODE_FREEZECAM = 2
		OBS_MODE_FIXED = 3
		OBS_MODE_IN_EYE = 4
		OBS_MODE_CHASE = 5
		OBS_MODE_POI = 6
		OBS_MODE_ROAMING = 7
		NUM_OBSERVER_MODES = 8
	}
	EStopwatchState = {
		STOPWATCH_CAPTURE_TIME_NOT_SET = 0
		STOPWATCH_RUNNING = 1
		STOPWATCH_OVERTIME = 2
	}
	ETFBotDifficultyType = {
		EASY = 0
		NORMAL = 1
		HARD = 2
		EXPERT = 3
		NUM_DIFFICULTY_LEVELS = 4
		UNDEFINED = -1
	}
	ETFClass = {
		TF_CLASS_UNDEFINED = 0
		TF_CLASS_SCOUT = 1
		TF_CLASS_SNIPER = 2
		TF_CLASS_SOLDIER = 3
		TF_CLASS_DEMOMAN = 4
		TF_CLASS_MEDIC = 5
		TF_CLASS_HEAVYWEAPONS = 6
		TF_CLASS_PYRO = 7
		TF_CLASS_SPY = 8
		TF_CLASS_ENGINEER = 9
		TF_CLASS_CIVILIAN = 10
		TF_CLASS_COUNT_ALL = 11
		TF_CLASS_RANDOM = 12
	}
	ETFCond = {
		TF_COND_AIMING = 0
		TF_COND_ZOOMED = 1
		TF_COND_DISGUISING = 2
		TF_COND_DISGUISED = 3
		TF_COND_STEALTHED = 4
		TF_COND_INVULNERABLE = 5
		TF_COND_TELEPORTED = 6
		TF_COND_TAUNTING = 7
		TF_COND_INVULNERABLE_WEARINGOFF = 8
		TF_COND_STEALTHED_BLINK = 9
		TF_COND_SELECTED_TO_TELEPORT = 10
		TF_COND_CRITBOOSTED = 11
		TF_COND_TMPDAMAGEBONUS = 12
		TF_COND_FEIGN_DEATH = 13
		TF_COND_PHASE = 14
		TF_COND_STUNNED = 15
		TF_COND_OFFENSEBUFF = 16
		TF_COND_SHIELD_CHARGE = 17
		TF_COND_DEMO_BUFF = 18
		TF_COND_ENERGY_BUFF = 19
		TF_COND_RADIUSHEAL = 20
		TF_COND_HEALTH_BUFF = 21
		TF_COND_BURNING = 22
		TF_COND_HEALTH_OVERHEALED = 23
		TF_COND_URINE = 24
		TF_COND_BLEEDING = 25
		TF_COND_DEFENSEBUFF = 26
		TF_COND_MAD_MILK = 27
		TF_COND_MEGAHEAL = 28
		TF_COND_REGENONDAMAGEBUFF = 29
		TF_COND_MARKEDFORDEATH = 30
		TF_COND_NOHEALINGDAMAGEBUFF = 31
		TF_COND_SPEED_BOOST = 32
		TF_COND_CRITBOOSTED_PUMPKIN = 33
		TF_COND_CRITBOOSTED_USER_BUFF = 34
		TF_COND_CRITBOOSTED_DEMO_CHARGE = 35
		TF_COND_SODAPOPPER_HYPE = 36
		TF_COND_CRITBOOSTED_FIRST_BLOOD = 37
		TF_COND_CRITBOOSTED_BONUS_TIME = 38
		TF_COND_CRITBOOSTED_CTF_CAPTURE = 39
		TF_COND_CRITBOOSTED_ON_KILL = 40
		TF_COND_CANNOT_SWITCH_FROM_MELEE = 41
		TF_COND_DEFENSEBUFF_NO_CRIT_BLOCK = 42
		TF_COND_REPROGRAMMED = 43
		TF_COND_CRITBOOSTED_RAGE_BUFF = 44
		TF_COND_DEFENSEBUFF_HIGH = 45
		TF_COND_SNIPERCHARGE_RAGE_BUFF = 46
		TF_COND_DISGUISE_WEARINGOFF = 47
		TF_COND_MARKEDFORDEATH_SILENT = 48
		TF_COND_DISGUISED_AS_DISPENSER = 49
		TF_COND_SAPPED = 50
		TF_COND_INVULNERABLE_HIDE_UNLESS_DAMAGED = 51
		TF_COND_INVULNERABLE_USER_BUFF = 52
		TF_COND_HALLOWEEN_BOMB_HEAD = 53
		TF_COND_HALLOWEEN_THRILLER = 54
		TF_COND_RADIUSHEAL_ON_DAMAGE = 55
		TF_COND_CRITBOOSTED_CARD_EFFECT = 56
		TF_COND_INVULNERABLE_CARD_EFFECT = 57
		TF_COND_MEDIGUN_UBER_BULLET_RESIST = 58
		TF_COND_MEDIGUN_UBER_BLAST_RESIST = 59
		TF_COND_MEDIGUN_UBER_FIRE_RESIST = 60
		TF_COND_MEDIGUN_SMALL_BULLET_RESIST = 61
		TF_COND_MEDIGUN_SMALL_BLAST_RESIST = 62
		TF_COND_MEDIGUN_SMALL_FIRE_RESIST = 63
		TF_COND_STEALTHED_USER_BUFF = 64
		TF_COND_MEDIGUN_DEBUFF = 65
		TF_COND_STEALTHED_USER_BUFF_FADING = 66
		TF_COND_BULLET_IMMUNE = 67
		TF_COND_BLAST_IMMUNE = 68
		TF_COND_FIRE_IMMUNE = 69
		TF_COND_PREVENT_DEATH = 70
		TF_COND_MVM_BOT_STUN_RADIOWAVE = 71
		TF_COND_HALLOWEEN_SPEED_BOOST = 72
		TF_COND_HALLOWEEN_QUICK_HEAL = 73
		TF_COND_HALLOWEEN_GIANT = 74
		TF_COND_HALLOWEEN_TINY = 75
		TF_COND_HALLOWEEN_IN_HELL = 76
		TF_COND_HALLOWEEN_GHOST_MODE = 77
		TF_COND_MINICRITBOOSTED_ON_KILL = 78
		TF_COND_OBSCURED_SMOKE = 79
		TF_COND_PARACHUTE_ACTIVE = 80
		TF_COND_BLASTJUMPING = 81
		TF_COND_HALLOWEEN_KART = 82
		TF_COND_HALLOWEEN_KART_DASH = 83
		TF_COND_BALLOON_HEAD = 84
		TF_COND_MELEE_ONLY = 85
		TF_COND_SWIMMING_CURSE = 86
		TF_COND_FREEZE_INPUT = 87
		TF_COND_HALLOWEEN_KART_CAGE = 88
		TF_COND_DONOTUSE_0 = 89
		TF_COND_RUNE_STRENGTH = 90
		TF_COND_RUNE_HASTE = 91
		TF_COND_RUNE_REGEN = 92
		TF_COND_RUNE_RESIST = 93
		TF_COND_RUNE_VAMPIRE = 94
		TF_COND_RUNE_REFLECT = 95
		TF_COND_RUNE_PRECISION = 96
		TF_COND_RUNE_AGILITY = 97
		TF_COND_GRAPPLINGHOOK = 98
		TF_COND_GRAPPLINGHOOK_SAFEFALL = 99
		TF_COND_GRAPPLINGHOOK_LATCHED = 100
		TF_COND_GRAPPLINGHOOK_BLEEDING = 101
		TF_COND_AFTERBURN_IMMUNE = 102
		TF_COND_RUNE_KNOCKOUT = 103
		TF_COND_RUNE_IMBALANCE = 104
		TF_COND_CRITBOOSTED_RUNE_TEMP = 105
		TF_COND_PASSTIME_INTERCEPTION = 106
		TF_COND_SWIMMING_NO_EFFECTS = 107
		TF_COND_PURGATORY = 108
		TF_COND_RUNE_KING = 109
		TF_COND_RUNE_PLAGUE = 110
		TF_COND_RUNE_SUPERNOVA = 111
		TF_COND_PLAGUE = 112
		TF_COND_KING_BUFFED = 113
		TF_COND_TEAM_GLOWS = 114
		TF_COND_KNOCKED_INTO_AIR = 115
		TF_COND_COMPETITIVE_WINNER = 116
		TF_COND_COMPETITIVE_LOSER = 117
		TF_COND_HEALING_DEBUFF = 118
		TF_COND_PASSTIME_PENALTY_DEBUFF = 119
		TF_COND_GRAPPLED_TO_PLAYER = 120
		TF_COND_GRAPPLED_BY_PLAYER = 121
		TF_COND_PARACHUTE_DEPLOYED = 122
		TF_COND_GAS = 123
		TF_COND_BURNING_PYRO = 124
		TF_COND_ROCKETPACK = 125
		TF_COND_LOST_FOOTING = 126
		TF_COND_AIR_CURRENT = 127
		TF_COND_HALLOWEEN_HELL_HEAL = 128
		TF_COND_POWERUPMODE_DOMINANT = 129
		TF_COND_IMMUNE_TO_PUSHBACK = 130
		TF_COND_INVALID = -1
	}
	ETFDmgCustom = {
		TF_DMG_CUSTOM_NONE = 0
		TF_DMG_CUSTOM_HEADSHOT = 1
		TF_DMG_CUSTOM_BACKSTAB = 2
		TF_DMG_CUSTOM_BURNING = 3
		TF_DMG_WRENCH_FIX = 4
		TF_DMG_CUSTOM_MINIGUN = 5
		TF_DMG_CUSTOM_SUICIDE = 6
		TF_DMG_CUSTOM_TAUNTATK_HADOUKEN = 7
		TF_DMG_CUSTOM_BURNING_FLARE = 8
		TF_DMG_CUSTOM_TAUNTATK_HIGH_NOON = 9
		TF_DMG_CUSTOM_TAUNTATK_GRAND_SLAM = 10
		TF_DMG_CUSTOM_PENETRATE_MY_TEAM = 11
		TF_DMG_CUSTOM_PENETRATE_ALL_PLAYERS = 12
		TF_DMG_CUSTOM_TAUNTATK_FENCING = 13
		TF_DMG_CUSTOM_PENETRATE_NONBURNING_TEAMMATE = 14
		TF_DMG_CUSTOM_TAUNTATK_ARROW_STAB = 15
		TF_DMG_CUSTOM_TELEFRAG = 16
		TF_DMG_CUSTOM_BURNING_ARROW = 17
		TF_DMG_CUSTOM_FLYINGBURN = 18
		TF_DMG_CUSTOM_PUMPKIN_BOMB = 19
		TF_DMG_CUSTOM_DECAPITATION = 20
		TF_DMG_CUSTOM_TAUNTATK_GRENADE = 21
		TF_DMG_CUSTOM_BASEBALL = 22
		TF_DMG_CUSTOM_CHARGE_IMPACT = 23
		TF_DMG_CUSTOM_TAUNTATK_BARBARIAN_SWING = 24
		TF_DMG_CUSTOM_AIR_STICKY_BURST = 25
		TF_DMG_CUSTOM_DEFENSIVE_STICKY = 26
		TF_DMG_CUSTOM_PICKAXE = 27
		TF_DMG_CUSTOM_ROCKET_DIRECTHIT = 28
		TF_DMG_CUSTOM_TAUNTATK_UBERSLICE = 29
		TF_DMG_CUSTOM_PLAYER_SENTRY = 30
		TF_DMG_CUSTOM_STANDARD_STICKY = 31
		TF_DMG_CUSTOM_SHOTGUN_REVENGE_CRIT = 32
		TF_DMG_CUSTOM_TAUNTATK_ENGINEER_GUITAR_SMASH = 33
		TF_DMG_CUSTOM_BLEEDING = 34
		TF_DMG_CUSTOM_GOLD_WRENCH = 35
		TF_DMG_CUSTOM_CARRIED_BUILDING = 36
		TF_DMG_CUSTOM_COMBO_PUNCH = 37
		TF_DMG_CUSTOM_TAUNTATK_ENGINEER_ARM_KILL = 38
		TF_DMG_CUSTOM_FISH_KILL = 39
		TF_DMG_CUSTOM_TRIGGER_HURT = 40
		TF_DMG_CUSTOM_DECAPITATION_BOSS = 41
		TF_DMG_CUSTOM_STICKBOMB_EXPLOSION = 42
		TF_DMG_CUSTOM_AEGIS_ROUND = 43
		TF_DMG_CUSTOM_FLARE_EXPLOSION = 44
		TF_DMG_CUSTOM_BOOTS_STOMP = 45
		TF_DMG_CUSTOM_PLASMA = 46
		TF_DMG_CUSTOM_PLASMA_CHARGED = 47
		TF_DMG_CUSTOM_PLASMA_GIB = 48
		TF_DMG_CUSTOM_PRACTICE_STICKY = 49
		TF_DMG_CUSTOM_EYEBALL_ROCKET = 50
		TF_DMG_CUSTOM_HEADSHOT_DECAPITATION = 51
		TF_DMG_CUSTOM_TAUNTATK_ARMAGEDDON = 52
		TF_DMG_CUSTOM_FLARE_PELLET = 53
		TF_DMG_CUSTOM_CLEAVER = 54
		TF_DMG_CUSTOM_CLEAVER_CRIT = 55
		TF_DMG_CUSTOM_SAPPER_RECORDER_DEATH = 56
		TF_DMG_CUSTOM_MERASMUS_PLAYER_BOMB = 57
		TF_DMG_CUSTOM_MERASMUS_GRENADE = 58
		TF_DMG_CUSTOM_MERASMUS_ZAP = 59
		TF_DMG_CUSTOM_MERASMUS_DECAPITATION = 60
		TF_DMG_CUSTOM_CANNONBALL_PUSH = 61
		TF_DMG_CUSTOM_TAUNTATK_ALLCLASS_GUITAR_RIFF = 62
		TF_DMG_CUSTOM_THROWABLE = 63
		TF_DMG_CUSTOM_THROWABLE_KILL = 64
		TF_DMG_CUSTOM_SPELL_TELEPORT = 65
		TF_DMG_CUSTOM_SPELL_SKELETON = 66
		TF_DMG_CUSTOM_SPELL_MIRV = 67
		TF_DMG_CUSTOM_SPELL_METEOR = 68
		TF_DMG_CUSTOM_SPELL_LIGHTNING = 69
		TF_DMG_CUSTOM_SPELL_FIREBALL = 70
		TF_DMG_CUSTOM_SPELL_MONOCULUS = 71
		TF_DMG_CUSTOM_SPELL_BLASTJUMP = 72
		TF_DMG_CUSTOM_SPELL_BATS = 73
		TF_DMG_CUSTOM_SPELL_TINY = 74
		TF_DMG_CUSTOM_KART = 75
		TF_DMG_CUSTOM_GIANT_HAMMER = 76
		TF_DMG_CUSTOM_RUNE_REFLECT = 77
		TF_DMG_CUSTOM_DRAGONS_FURY_IGNITE = 78
		TF_DMG_CUSTOM_DRAGONS_FURY_BONUS_BURNING = 79
		TF_DMG_CUSTOM_SLAP_KILL = 80
		TF_DMG_CUSTOM_CROC = 81
		TF_DMG_CUSTOM_TAUNTATK_GASBLAST = 82
		TF_DMG_CUSTOM_AXTINGUISHER_BOOSTED = 83
		TF_DMG_CUSTOM_KRAMPUS_MELEE = 84
		TF_DMG_CUSTOM_KRAMPUS_RANGED = 85
		TF_DMG_CUSTOM_TAUNTATK_TRICKSHOT = 86
		TF_DMG_CUSTOM_NUTCRACKER = 87
		TF_DMG_CUSTOM_END = 88
	}
	ETFTeam = {
		TEAM_UNASSIGNED = null
		TEAM_SPECTATOR = 1
		TF_TEAM_PVE_DEFENDERS = 2
		TF_TEAM_RED = 2
		TF_TEAM_BLUE = 3
		TF_TEAM_PVE_INVADERS = 3
		TF_TEAM_COUNT = 4
		TF_TEAM_PVE_INVADERS_GIANTS = 4
		// TF_TEAM_HALLOWEEN = 5
		TEAM_ANY = -2
		TEAM_INVALID = -1
	}
	Math = {
		Zero = 0
		Epsilon = 1.19209e-07
		GoldenRatio = 1.61803
		One = 1
		Sqrt2 = 1.41421
		Sqrt3 = 1.73205
		E = 2.71828
		Pi = 3.14159
		Tau = 6.28319
	}
	Server = {
		ConstantNamingConvention = "Constants are named as follows: F -> flags, E -> enums, (nothing) -> random values/constants",
		DIST_EPSILON = 0.03125
		MAX_PLAYERS = 101
		MAX_EDICTS = 2048
	}
	FButtons = {
		IN_ATTACK = 1
		IN_JUMP = 2
		IN_DUCK = 4
		IN_FORWARD = 8
		IN_BACK = 16
		IN_USE = 32
		IN_CANCEL = 64
		IN_LEFT = 128
		IN_RIGHT = 256
		IN_MOVELEFT = 512
		IN_MOVERIGHT = 1024
		IN_ATTACK2 = 2048
		IN_RUN = 4096
		IN_RELOAD = 8192
		IN_ALT1 = 16384
		IN_ALT2 = 32768
		IN_SCORE = 65536
		IN_SPEED = 131072
		IN_WALK = 262144
		IN_ZOOM = 524288
		IN_WEAPON1 = 1048576
		IN_WEAPON2 = 2097152
		IN_BULLRUSH = 4194304
		IN_GRENADE1 = 8388608
		IN_GRENADE2 = 16777216
		IN_ATTACK3 = 33554432
	}
	FContents = {
		CONTENTS_EMPTY = null
		CONTENTS_SOLID = 1
		CONTENTS_WINDOW = 2
		CONTENTS_AUX = 4
		CONTENTS_GRATE = 8
		CONTENTS_SLIME = 16
		CONTENTS_WATER = 32
		CONTENTS_BLOCKLOS = 64
		CONTENTS_OPAQUE = 128
		LAST_VISIBLE_CONTENTS = 128
		ALL_VISIBLE_CONTENTS = 255
		CONTENTS_TESTFOGVOLUME = 256
		CONTENTS_UNUSED = 512
		CONTENTS_UNUSED6 = 1024
		CONTENTS_TEAM1 = 2048
		CONTENTS_TEAM2 = 4096
		CONTENTS_IGNORE_NODRAW_OPAQUE = 8192
		CONTENTS_MOVEABLE = 16384
		CONTENTS_AREAPORTAL = 32768
		CONTENTS_PLAYERCLIP = 65536
		CONTENTS_MONSTERCLIP = 131072
		CONTENTS_CURRENT_0 = 262144
		CONTENTS_CURRENT_90 = 524288
		CONTENTS_CURRENT_180 = 1048576
		CONTENTS_CURRENT_270 = 2097152
		CONTENTS_CURRENT_UP = 4194304
		CONTENTS_CURRENT_DOWN = 8388608
		CONTENTS_ORIGIN = 16777216
		CONTENTS_MONSTER = 33554432
		CONTENTS_DEBRIS = 67108864
		CONTENTS_DETAIL = 134217728
		CONTENTS_TRANSLUCENT = 268435456
		CONTENTS_LADDER = 536870912
		CONTENTS_HITBOX = 1073741824
	}
	FDmgType = {
		DMG_GENERIC = null
		DMG_CRUSH = 1
		DMG_BULLET = 2
		DMG_SLASH = 4
		DMG_BURN = 8
		DMG_VEHICLE = 16
		DMG_FALL = 32
		DMG_BLAST = 64
		DMG_CLUB = 128
		DMG_SHOCK = 256
		DMG_SONIC = 512
		DMG_ENERGYBEAM = 1024
		DMG_PREVENT_PHYSICS_FORCE = 2048
		DMG_NEVERGIB = 4096
		DMG_ALWAYSGIB = 8192
		DMG_DROWN = 16384
		DMG_PARALYZE = 32768
		DMG_NERVEGAS = 65536
		DMG_POISON = 131072
		DMG_RADIATION = 262144
		DMG_DROWNRECOVER = 524288
		DMG_ACID = 1048576
		DMG_SLOWBURN = 2097152
		DMG_REMOVENORAGDOLL = 4194304
		DMG_PHYSGUN = 8388608
		DMG_PLASMA = 16777216
		DMG_AIRBOAT = 33554432
		DMG_DISSOLVE = 67108864
		DMG_BLAST_SURFACE = 134217728
		DMG_DIRECT = 268435456
		DMG_BUCKSHOT = 536870912
	}
	FEntityEffects = {
		EF_BONEMERGE = 1
		EF_BRIGHTLIGHT = 2
		EF_DIMLIGHT = 4
		EF_NOINTERP = 8
		EF_MAX_BITS = 10
		EF_NOSHADOW = 16
		EF_NODRAW = 32
		EF_NORECEIVESHADOW = 64
		EF_BONEMERGE_FASTCULL = 128
		EF_ITEM_BLINK = 256
		EF_PARENT_ANIMATES = 512
	}
	FEntityEFlags = {
		EFL_KILLME = 1
		EFL_DORMANT = 2
		EFL_NOCLIP_ACTIVE = 4
		EFL_SETTING_UP_BONES = 8
		EFL_HAS_PLAYER_CHILD = 16
		EFL_KEEP_ON_RECREATE_ENTITIES = 16
		EFL_DIRTY_SHADOWUPDATE = 32
		EFL_NOTIFY = 64
		EFL_FORCE_CHECK_TRANSMIT = 128
		EFL_BOT_FROZEN = 256
		EFL_SERVER_ONLY = 512
		EFL_NO_AUTO_EDICT_ATTACH = 1024
		EFL_DIRTY_ABSTRANSFORM = 2048
		EFL_DIRTY_ABSVELOCITY = 4096
		EFL_DIRTY_ABSANGVELOCITY = 8192
		EFL_DIRTY_SURROUNDING_COLLISION_BOUNDS = 16384
		EFL_DIRTY_SPATIAL_PARTITION = 32768
		EFL_FORCE_ALLOW_MOVEPARENT = 65536
		EFL_IN_SKYBOX = 131072
		EFL_USE_PARTITION_WHEN_NOT_SOLID = 262144
		EFL_TOUCHING_FLUID = 524288
		EFL_IS_BEING_LIFTED_BY_BARNACLE = 1048576
		EFL_NO_ROTORWASH_PUSH = 2097152
		EFL_NO_THINK_FUNCTION = 4194304
		EFL_NO_GAME_PHYSICS_SIMULATION = 8388608
		EFL_CHECK_UNTOUCH = 16777216
		EFL_DONTBLOCKLOS = 33554432
		EFL_DONTWALKON = 67108864
		EFL_NO_DISSOLVE = 134217728
		EFL_NO_MEGAPHYSCANNON_RAGDOLL = 268435456
		EFL_NO_WATER_VELOCITY_CHANGE = 536870912
		EFL_NO_PHYSCANNON_INTERACTION = 1073741824
		EFL_NO_DAMAGE_FORCES = 2147483648
	}
	FHideHUD = {
		HIDEHUD_WEAPONSELECTION = 1
		HIDEHUD_FLASHLIGHT = 2
		HIDEHUD_ALL = 4
		HIDEHUD_HEALTH = 8
		HIDEHUD_PLAYERDEAD = 16
		HIDEHUD_BITCOUNT = 18
		HIDEHUD_NEEDSUIT = 32
		HIDEHUD_MISCSTATUS = 64
		HIDEHUD_CHAT = 128
		HIDEHUD_CROSSHAIR = 256
		HIDEHUD_VEHICLE_CROSSHAIR = 512
		HIDEHUD_INVEHICLE = 1024
		HIDEHUD_BONUS_PROGRESS = 2048
		HIDEHUD_BUILDING_STATUS = 4096
		HIDEHUD_CLOAK_AND_FEIGN = 8192
		HIDEHUD_PIPES_AND_CHARGE = 16384
		HIDEHUD_METAL = 32768
		HIDEHUD_TARGET_ID = 65536
		HIDEHUD_MATCH_STATUS = 131072
	}
	FNavAttributeType = {
		NAV_MESH_INVALID = 0
		NAV_MESH_CROUCH = 1
		NAV_MESH_JUMP = 2
		NAV_MESH_PRECISE = 4
		NAV_MESH_NO_JUMP = 8
		NAV_MESH_STOP = 16
		NAV_MESH_RUN = 32
		NAV_MESH_WALK = 64
		NAV_MESH_AVOID = 128
		NAV_MESH_TRANSIENT = 256
		NAV_MESH_DONT_HIDE = 512
		NAV_MESH_STAND = 1024
		NAV_MESH_NO_HOSTAGES = 2048
		NAV_MESH_STAIRS = 4096
		NAV_MESH_NO_MERGE = 8192
		NAV_MESH_OBSTACLE_TOP = 16384
		NAV_MESH_CLIFF = 32768
		NAV_MESH_FIRST_CUSTOM = 65536
		NAV_MESH_LAST_CUSTOM = 67108864
		NAV_MESH_FUNC_COST = 536870912
		NAV_MESH_HAS_ELEVATOR = 1073741824
		NAV_MESH_NAV_BLOCKER = 2147483648
	}
	FPlayer = {
		FL_ONGROUND = 1
		FL_DUCKING = 2
		FL_ANIMDUCKING = 4
		FL_WATERJUMP = 8
		PLAYER_FLAG_BITS = 11
		FL_ONTRAIN = 16
		FL_INRAIN = 32
		FL_FROZEN = 64
		FL_ATCONTROLS = 128
		FL_CLIENT = 256
		FL_FAKECLIENT = 512
		FL_INWATER = 1024
		FL_FLY = 2048
		FL_SWIM = 4096
		FL_CONVEYOR = 8192
		FL_NPC = 16384
		FL_GODMODE = 32768
		FL_NOTARGET = 65536
		FL_AIMTARGET = 131072
		FL_PARTIALGROUND = 262144
		FL_STATICPROP = 524288
		FL_GRAPHED = 1048576
		FL_GRENADE = 2097152
		FL_STEPMOVEMENT = 4194304
		FL_DONTTOUCH = 8388608
		FL_BASEVELOCITY = 16777216
		FL_WORLDBRUSH = 33554432
		FL_OBJECT = 67108864
		FL_KILLME = 134217728
		FL_ONFIRE = 268435456
		FL_DISSOLVING = 536870912
		FL_TRANSRAGDOLL = 1073741824
		FL_UNBLOCKABLE_BY_PLAYER = 2147483648
	}
	FSolid = {
		FSOLID_CUSTOMRAYTEST = 1
		FSOLID_CUSTOMBOXTEST = 2
		FSOLID_NOT_SOLID = 4
		FSOLID_TRIGGER = 8
		FSOLID_MAX_BITS = 10
		FSOLID_NOT_STANDABLE = 16
		FSOLID_VOLUME_CONTENTS = 32
		FSOLID_FORCE_WORLD_ALIGNED = 64
		FSOLID_USE_TRIGGER_BOUNDS = 128
		FSOLID_ROOT_PARENT_ALIGNED = 256
		FSOLID_TRIGGER_TOUCH_DEBRIS = 512
	}
	FSurf = {
		SURF_LIGHT = 1
		SURF_SKY2D = 2
		SURF_SKY = 4
		SURF_WARP = 8
		SURF_TRANS = 16
		SURF_NOPORTAL = 32
		SURF_TRIGGER = 64
		SURF_NODRAW = 128
		SURF_HINT = 256
		SURF_SKIP = 512
		SURF_NOLIGHT = 1024
		SURF_BUMPLIGHT = 2048
		SURF_NOSHADOWS = 4096
		SURF_NODECALS = 8192
		SURF_NOCHOP = 16384
		SURF_HITBOX = 32768
	}
	FTaunts = {
		TAUNT_BASE_WEAPON = 0
		TAUNT_MISC_ITEM = 1
		TAUNT_SHOW_ITEM = 2
		TAUNT_LONG = 3
		TAUNT_SPECIAL = 4
	}
	FTFBotAttributeType = {
		REMOVE_ON_DEATH = 1
		AGGRESSIVE = 2
		IS_NPC = 4
		SUPPRESS_FIRE = 8
		DISABLE_DODGE = 16
		BECOME_SPECTATOR_ON_DEATH = 32
		QUOTA_MANANGED = 64
		RETAIN_BUILDINGS = 128
		SPAWN_WITH_FULL_CHARGE = 256
		ALWAYS_CRIT = 512
		IGNORE_ENEMIES = 1024
		HOLD_FIRE_UNTIL_FULL_RELOAD = 2048
		PRIORITIZE_DEFENSE = 4096
		ALWAYS_FIRE_WEAPON = 8192
		TELEPORT_TO_HINT = 16384
		MINIBOSS = 32768
		USE_BOSS_HEALTH_BAR = 65536
		IGNORE_FLAG = 131072
		AUTO_JUMP = 262144
		AIR_CHARGE_ONLY = 524288
		PREFER_VACCINATOR_BULLETS = 1048576
		PREFER_VACCINATOR_BLAST = 2097152
		PREFER_VACCINATOR_FIRE = 4194304
		BULLET_IMMUNE = 8388608
		BLAST_IMMUNE = 16777216
		FIRE_IMMUNE = 33554432
		PARACHUTE = 67108864
		PROJECTILE_SHIELD = 134217728
	}
	FTFNavAttributeType = {
		TF_NAV_INVALID = 0
		TF_NAV_BLOCKED = 1
		TF_NAV_SPAWN_ROOM_RED = 2
		TF_NAV_SPAWN_ROOM_BLUE = 4
		TF_NAV_SPAWN_ROOM_EXIT = 8
		TF_NAV_HAS_AMMO = 16
		TF_NAV_HAS_HEALTH = 32
		TF_NAV_CONTROL_POINT = 64
		TF_NAV_BLUE_SENTRY_DANGER = 128
		TF_NAV_RED_SENTRY_DANGER = 256
		TF_NAV_BLUE_SETUP_GATE = 2048
		TF_NAV_RED_SETUP_GATE = 4096
		TF_NAV_BLOCKED_AFTER_POINT_CAPTURE = 8192
		TF_NAV_BLOCKED_UNTIL_POINT_CAPTURE = 16384
		TF_NAV_BLUE_ONE_WAY_DOOR = 32768
		TF_NAV_RED_ONE_WAY_DOOR = 65536
		TF_NAV_WITH_SECOND_POINT = 131072
		TF_NAV_WITH_THIRD_POINT = 262144
		TF_NAV_WITH_FOURTH_POINT = 524288
		TF_NAV_WITH_FIFTH_POINT = 1048576
		TF_NAV_SNIPER_SPOT = 2097152
		TF_NAV_SENTRY_SPOT = 4194304
		TF_NAV_ESCAPE_ROUTE = 8388608
		TF_NAV_ESCAPE_ROUTE_VISIBLE = 16777216
		TF_NAV_NO_SPAWNING = 33554432
		TF_NAV_RESCUE_CLOSET = 67108864
		TF_NAV_BOMB_CAN_DROP_HERE = 134217728
		TF_NAV_DOOR_NEVER_BLOCKS = 268435456
		TF_NAV_DOOR_ALWAYS_BLOCKS = 536870912
		TF_NAV_UNBLOCKABLE = 1073741824
		TF_NAV_PERSISTENT_ATTRIBUTES = 1988098048
	}
}

/** @type {[integer]} */
ScriptDebugDefaultWatchColor <- [0, 192, 0]
/** @type {bool} */
ScriptDebugDrawTextEnabled <- true
/** @type {bool} */
ScriptDebugDrawWatchesEnabled <- true
/** @type {bool} */
ScriptDebugInDebugDraw <- false
/** @type {array} */
ScriptDebugText <- []
/** @type {integer} */
ScriptDebugTextIndent <- 0
/** @type {table} */
ScriptDebugTextFilters <- {}
/** @type {table} */
ScriptDebugTraces <- {}
/** @type {bool} */
ScriptDebugTraceAllOn <- false
/** @type {array} */
ScriptDebugWatches <- []

/** @type {CBaseEntity} */
activator <- null

/** @type {CBaseEntity} */
caller <- null


// Suggestions

/**
 * Entity function that is called after the script executes,
 * but before the entity is initialized.
 * Can be used to call precache functions for models and sounds on map load.
 *
 * **Tip:** This can also be used to modify keyvalues on the entity, and
 * it will use the new values when initializing.
 * @suggestion {table}
 * @type {function}
 */
function Precache();

/**
 * Global function called after an entity with an script assigned spawns
 * (i.e. vscripts keyvalue is not blank).
 * Unlike `OnPostSpawn`, this is called immediately and therefore on map respawn,
 * some entities may not exist during this point.
 * @suggestion {table}
 * @type {function}
 * @param {table} scope
 */
function ConnectOutputs(scope);

/**
 * Entity function called after the entity is spawned and initialized,
 * at the end of the frame. When map entities are respawned, this effectively
 * runs after all scripts, players etc have been loaded. This could be used
 * to have an entity register itself with a master script, or adjusting
 * the entity parameters in a programmatic way.
 * @suggestion {table}
 * @type {function}
 */
function OnPostSpawn();

/**
 * Called each time an entity takes damage. The script can modify the table
 * entries not prefixed with const, and these will be sent back to the game code.
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * const_entity: CBaseEntity
 * inflictor: CBaseEntity|null
 * weapon: CBaseEntity|null
 * attacker: CBaseEntity|null
 * damage: float
 * max_damage: float
 * damage_bonus: float
 * damage_bonus_provider: CBaseEntity|null
 * const_base_damage: float
 * damage_force: Vector
 * damage_for_force_calc: float
 * damage_position: Vector
 * reported_position: Vector
 * damage_type: integer
 * damage_custom: integer
 * damage_stats: integer
 * force_friendly_fire: bool
 * ammo_type: integer
 * player_penetration_count: integer
 * damaged_other_players: integer
 * crit_type: integer
 * early_out: bool
 * ```
 */
function OnScriptHook_OnTakeDamage(params);

// OnGameEvent

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * player: integer
 * achievement: integer
 * ```
 */
function OnGameEvent_achievement_earned(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * achievement_name: string
 * cur_val: integer
 * max_val: integer
 * ```
 */
function OnGameEvent_achievement_event(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * achievement_id: integer
 * cur_val: integer
 * max_val: integer
 * ```
 */
function OnGameEvent_achievement_increment(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * ammo_index: integer
 * amount: integer
 * total: integer
 * ```
 */
function OnGameEvent_ammo_pickup(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * team: integer
 * streak: integer
 * ```
 */
function OnGameEvent_arena_match_maxstreak(params);

/**
 * Called when round is active, players can move.
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 */
function OnGameEvent_arena_round_start(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * panel_style: integer
 * winning_team: integer
 * winreason: integer
 * cappers: string
 * flagcaplimit: integer
 * blue_score: integer
 * red_score: integer
 * blue_score_prev: integer
 * red_score_prev: integer
 * round_complete: integer
 * player_1: integer
 * player_1_damage: integer
 * player_1_healing: integer
 * player_1_lifetime: integer
 * player_1_kills: integer
 * player_2: integer
 * player_2_damage: integer
 * player_2_healing: integer
 * player_2_lifetime: integer
 * player_2_kills: integer
 * player_3: integer
 * player_3_damage: integer
 * player_3_healing: integer
 * player_3_lifetime: integer
 * player_3_kills: integer
 * player_4: integer
 * player_4_damage: integer
 * player_4_healing: integer
 * player_4_lifetime: integer
 * player_4_kills: integer
 * player_5: integer
 * player_5_damage: integer
 * player_5_healing: integer
 * player_5_lifetime: integer
 * player_5_kills: integer
 * player_6: integer
 * player_6_damage: integer
 * player_6_healing: integer
 * player_6_lifetime: integer
 * player_6_kills: integer
 * ```
 */
function OnGameEvent_arena_win_panel(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * attachedEntity: integer
 * shooter: integer
 * boneIndexAttached: integer
 * bonePositionX: float
 * bonePositionY: float
 * bonePositionZ: float
 * boneAnglesX: float
 * boneAnglesY: float
 * boneAnglesZ: float
 * projectileType: integer
 * isCrit: bool
 * ```
 */
function OnGameEvent_arrow_impact(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * numadvanced: integer
 * numbronze: integer
 * numsilver: integer
 * numgold: integer
 * ```
 */
function OnGameEvent_bonus_updated(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * entindex: integer
 * userid: integer
 * material: integer
 * ```
 */
function OnGameEvent_break_breakable(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * entindex: integer
 * userid: integer
 * ```
 */
function OnGameEvent_break_prop(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * building: integer
 * healer: integer
 * amount: integer
 * ```
 */
function OnGameEvent_building_healed(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * userid: integer
 * ```
 */
function OnGameEvent_christmas_gift_grab(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * player: integer
 * panel: integer
 * line: integer
 * x: float
 * y: float
 * ```
 */
function OnGameEvent_cl_drawline(params);

/**
 * Client tries to connect to server.
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * address: string
 * ip: integer
 * port: integer
 * source: string
 * ```
 */
function OnGameEvent_client_beginconnect(params);

/**
 * Client has completed the challenge / handshake process and is in SIGNONSTATE_CONNECTED.
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * address: string
 * ip: integer
 * port: integer
 * ```
 */
function OnGameEvent_client_connected(params);

/**
 * Client side disconnect message.
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * message: string
 * ```
 */
function OnGameEvent_client_disconnect(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * address: string
 * ip: integer
 * port: integer
 * ```
 */
function OnGameEvent_client_fullconnect(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * index: integer
 * kills_rank: integer
 * score_rank: integer
 * damage_rank: integer
 * healing_rank: integer
 * support_rank: integer
 * ```
 */
function OnGameEvent_competitive_stats_update(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 */
function OnGameEvent_competitive_victory(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * index: integer
 * ```
 */
function OnGameEvent_conga_kill(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * player: integer
 * area: integer
 * ```
 */
function OnGameEvent_controlpoint_endtouch(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * player: integer
 * int_data: integer
 * ```
 */
function OnGameEvent_controlpoint_fake_capture(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * player: integer
 * int_data: integer
 * ```
 */
function OnGameEvent_controlpoint_fake_capture_mult(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * player: integer
 * ```
 */
function OnGameEvent_controlpoint_pulse_element(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * player: integer
 * area: integer
 * ```
 */
function OnGameEvent_controlpoint_starttouch(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * index: integer
 * ```
 */
function OnGameEvent_controlpoint_updatecapping(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * index: integer
 * ```
 */
function OnGameEvent_controlpoint_updateimages(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * index: integer
 * ```
 */
function OnGameEvent_controlpoint_updatelayout(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * index: integer
 * ```
 */
function OnGameEvent_controlpoint_updateowner(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * player: integer
 * ```
 */
function OnGameEvent_cross_spectral_bridge(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * healer: integer
 * target: integer
 * amount: integer
 * ```
 */
function OnGameEvent_crossbow_heal(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * capping_team: integer
 * capping_team_score: integer
 * ```
 */
function OnGameEvent_ctf_flag_captured(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * mitigator: integer
 * damaged: integer
 * amount: integer
 * itemdefindex: integer
 * ```
 */
function OnGameEvent_damage_mitigated(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * preventor: integer
 * victim: integer
 * amount: integer
 * condition: integer
 * ```
 */
function OnGameEvent_damage_prevented(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * entindex: integer
 * ```
 */
function OnGameEvent_damage_resisted(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * spy: integer
 * attacker: integer
 * ```
 */
function OnGameEvent_deadringer_cheat_death(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * player: integer
 * ```
 */
function OnGameEvent_demoman_det_stickies(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * buff_type: integer
 * buff_owner: integer
 * ```
 */
function OnGameEvent_deploy_buff_banner(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * team: integer
 * ```
 */
function OnGameEvent_doomsday_rocket_open(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * killer: integer
 * score_type: integer
 * initiator: integer
 * target: integer
 * initiator_score: integer
 * target_score: integer
 * ```
 */
function OnGameEvent_duel_status(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * vehicle: integer
 * ```
 */
function OnGameEvent_enter_vehicle(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * entindex_killed: integer
 * entindex_attacker: integer
 * entindex_inflictor: integer
 * damagebits: integer
 * ```
 */
function OnGameEvent_entity_killed(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * killer: integer
 * victim: integer
 * ```
 */
function OnGameEvent_environmental_death(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * player: integer
 * ```
 */
function OnGameEvent_escape_hell(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * player: integer
 * ```
 */
function OnGameEvent_escaped_loot_island(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * level: integer
 * time_remaining: integer
 * ```
 */
function OnGameEvent_eyeball_boss_escape_imminent(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * level: integer
 * ```
 */
function OnGameEvent_eyeball_boss_escaped(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * level: integer
 * ```
 */
function OnGameEvent_eyeball_boss_killed(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * level: integer
 * player_entindex: integer
 * ```
 */
function OnGameEvent_eyeball_boss_killer(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * level: integer
 * player_entindex: integer
 * ```
 */
function OnGameEvent_eyeball_boss_stunned(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * level: integer
 * ```
 */
function OnGameEvent_eyeball_boss_summoned(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * userid: integer
 * victim_entindex: integer
 * inflictor_entindex: integer
 * attacker: integer
 * weapon: string
 * weaponid: integer
 * damagebits: integer
 * customkill: integer
 * assister: integer
 * weapon_logclassname: string
 * stun_flags: integer
 * death_flags: integer
 * silent_kill: bool
 * assister_fallback: string
 * ```
 */
function OnGameEvent_fish_notice(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * userid: integer
 * victim_entindex: integer
 * inflictor_entindex: integer
 * attacker: integer
 * weapon: string
 * weaponid: integer
 * damagebits: integer
 * customkill: integer
 * assister: integer
 * weapon_logclassname: string
 * stun_flags: integer
 * death_flags: integer
 * silent_kill: bool
 * assister_fallback: string
 * ```
 */
function OnGameEvent_fish_notice__arm(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 */
function OnGameEvent_flag_carried_in_detection_zone(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * entindex: integer
 * ```
 */
function OnGameEvent_flare_ignite_npc(params);

/**
 * A game ended.
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * winner: integer
 * ```
 */
function OnGameEvent_game_end(params);

/**
 * Sent when a new game is started.
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 */
function OnGameEvent_game_init(params);

/**
 * A message send by game logic to everyone.
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * target: integer
 * text: string
 * ```
 */
function OnGameEvent_game_message(params);

/**
 * A new game starts.
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * roundslimit: integer
 * timelimit: integer
 * fraglimit: integer
 * objective: string
 * ```
 */
function OnGameEvent_game_start(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 */
function OnGameEvent_gameui_activate(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 */
function OnGameEvent_gameui_hide(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * igniter: integer
 * douser: integer
 * victim: integer
 * ```
 */
function OnGameEvent_gas_doused_player_ignited(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * boss: integer
 * killer: integer
 * ```
 */
function OnGameEvent_halloween_boss_killed(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * collector: integer
 * ```
 */
function OnGameEvent_halloween_duck_collected(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * userid: integer
 * ```
 */
function OnGameEvent_halloween_pumpkin_grab(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * player: integer
 * ```
 */
function OnGameEvent_halloween_skeleton_killed(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * intended_target: integer
 * collecting_player: integer
 * soul_count: integer
 * ```
 */
function OnGameEvent_halloween_soul_collected(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 */
function OnGameEvent_helicopter_grenade_punt_miss(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 */
function OnGameEvent_host_quit(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * player: integer
 * ```
 */
function OnGameEvent_intro_finish(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * player: integer
 * ```
 */
function OnGameEvent_intro_nextcamera(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * player: integer
 * quality: integer
 * method: integer
 * itemdef: integer
 * isstrange: integer
 * isunusual: integer
 * wear: float
 * ```
 */
function OnGameEvent_item_found(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * userid: integer
 * item: string
 * ```
 */
function OnGameEvent_item_pickup(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 */
function OnGameEvent_item_schema_initialized(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * killer: integer
 * victim: integer
 * ```
 */
function OnGameEvent_kill_in_hell(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * index: integer
 * ```
 */
function OnGameEvent_kill_refills_meter(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * cp: integer
 * killer: integer
 * victim: integer
 * assister: integer
 * ```
 */
function OnGameEvent_killed_capping_player(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * vehicle: integer
 * ```
 */
function OnGameEvent_leave_vehicle(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * userid: integer
 * attacker: integer
 * healing: integer
 * charged: bool
 * ```
 */
function OnGameEvent_medic_death(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * userid: integer
 * medic: integer
 * ```
 */
function OnGameEvent_medic_defended(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * userid: integer
 * damage: float
 * ```
 */
function OnGameEvent_medigun_shield_blocked_damage(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * level: integer
 * time_remaining: integer
 * ```
 */
function OnGameEvent_merasmus_escape_warning(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * level: integer
 * ```
 */
function OnGameEvent_merasmus_escaped(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * level: integer
 * ```
 */
function OnGameEvent_merasmus_killed(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * player: integer
 * ```
 */
function OnGameEvent_merasmus_prop_found(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * player: integer
 * ```
 */
function OnGameEvent_merasmus_stunned(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * level: integer
 * ```
 */
function OnGameEvent_merasmus_summoned(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * team: integer
 * type: integer
 * ```
 */
function OnGameEvent_minigame_win(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * player: integer
 * game: integer
 * ```
 */
function OnGameEvent_minigame_won(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * index: integer
 * ```
 */
function OnGameEvent_mvm_adv_wave_complete_no_gates(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 */
function OnGameEvent_mvm_adv_wave_killed_stun_radio(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * wave_index: integer
 * max_waves: integer
 * advanced: integer
 * ```
 */
function OnGameEvent_mvm_begin_wave(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 */
function OnGameEvent_mvm_bomb_alarm_triggered(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * level: integer
 * ```
 */
function OnGameEvent_mvm_bomb_carrier_killed(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * player: integer
 * ```
 */
function OnGameEvent_mvm_bomb_deploy_reset_by_player(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * player: integer
 * ```
 */
function OnGameEvent_mvm_bomb_reset_by_player(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 */
function OnGameEvent_mvm_creditbonus_all(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 */
function OnGameEvent_mvm_creditbonus_all_advanced(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 */
function OnGameEvent_mvm_creditbonus_wave(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * player: integer
 * ```
 */
function OnGameEvent_mvm_kill_robot_delivering_bomb(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 */
function OnGameEvent_mvm_mannhattan_pit(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * player: integer
 * ```
 */
function OnGameEvent_mvm_medic_powerup_shared(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * mission: string
 * ```
 */
function OnGameEvent_mvm_mission_complete(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * class: integer
 * count: integer
 * ```
 */
function OnGameEvent_mvm_mission_update(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * player: integer
 * currency: integer
 * ```
 */
function OnGameEvent_mvm_pickup_currency(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * player: integer
 * ```
 */
function OnGameEvent_mvm_quick_sentry_upgrade(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 */
function OnGameEvent_mvm_reset_stats(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * player: integer
 * ```
 */
function OnGameEvent_mvm_scout_marked_for_death(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * player: integer
 * det_x: float
 * det_y: float
 * det_z: float
 * ```
 */
function OnGameEvent_mvm_sentrybuster_detonate(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * sentry_buster: integer
 * ```
 */
function OnGameEvent_mvm_sentrybuster_killed(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * userid: integer
 * currency: integer
 * ```
 */
function OnGameEvent_mvm_sniper_headshot_currency(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 */
function OnGameEvent_mvm_tank_destroyed_by_players(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * advanced: bool
 * ```
 */
function OnGameEvent_mvm_wave_complete(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 */
function OnGameEvent_mvm_wave_failed(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * area: integer
 * blocked: bool
 * ```
 */
function OnGameEvent_nav_blocked(params);

/**
 * Fired when an Engineer building (obj_sentrygun, obj_dispenser, obj_teleporter), base_boss, MvM tank
 * (tank_boss) or Halloween enemy (headless_hatman, eyeball_boss, merasmus, tf_zombie) is damaged.
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * entindex: integer
 * health: integer
 * attacker_player: integer
 * weaponid: integer
 * damageamount: integer
 * crit: bool
 * boss: integer
 * ```
 */
function OnGameEvent_npc_hurt(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * index: integer
 * count: integer
 * ```
 */
function OnGameEvent_num_cappers_changed(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * userid: integer
 * ownerid: integer
 * weaponid: integer
 * object_entindex: integer
 * ```
 */
function OnGameEvent_object_deflected(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * userid: integer
 * attacker: integer
 * assister: integer
 * weapon: string
 * weaponid: integer
 * objecttype: integer
 * index: integer
 * was_building: bool
 * team: integer
 * ```
 */
function OnGameEvent_object_destroyed(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * userid: integer
 * objecttype: integer
 * index: integer
 * ```
 */
function OnGameEvent_object_detonated(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * userid: integer
 * objecttype: integer
 * index: integer
 * ```
 */
function OnGameEvent_object_removed(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 */
function OnGameEvent_overtime_nag(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * owner: integer
 * blocker: integer
 * ```
 */
function OnGameEvent_pass_ball_blocked(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * victim: integer
 * attacker: integer
 * ```
 */
function OnGameEvent_pass_ball_stolen(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * owner: integer
 * attacker: integer
 * ```
 */
function OnGameEvent_pass_free(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * owner: integer
 * team: integer
 * ```
 */
function OnGameEvent_pass_get(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * passer: integer
 * catcher: integer
 * dist: float
 * duration: float
 * ```
 */
function OnGameEvent_pass_pass_caught(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * scorer: integer
 * assister: integer
 * points: integer
 * ```
 */
function OnGameEvent_pass_score(params);

/**
 * Tip: `index`: To retrieve the entity index and therefore the script handle:
 * EntIndexToHScript(params.index & (Constants.Server.MAX_EDICTS - 1))
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * index: integer
 * ```
 */
function OnGameEvent_path_track_passed(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * pusher: integer
 * distance: integer
 * ```
 */
function OnGameEvent_payload_pushed(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * entindex: integer
 * ```
 */
function OnGameEvent_physgun_pickup(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * game_over: bool
 * ```
 */
function OnGameEvent_player_abandoned_match(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * userid: integer
 * ```
 */
function OnGameEvent_player_activate(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * userid: integer
 * ```
 */
function OnGameEvent_player_askedforball(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * userid: integer
 * buff_owner: integer
 * buff_type: integer
 * ```
 */
function OnGameEvent_player_buff(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * userid: integer
 * object: integer
 * index: integer
 * ```
 */
function OnGameEvent_player_builtobject(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * player: integer
 * cost: integer
 * ```
 */
function OnGameEvent_player_buyback(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * userid: integer
 * object: integer
 * index: integer
 * ```
 */
function OnGameEvent_player_carryobject(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * userid: integer
 * class: integer
 * ```
 */
function OnGameEvent_player_changeclass(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * userid: integer
 * oldname: string
 * newname: string
 * ```
 */
function OnGameEvent_player_changename(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * userid: integer
 * targetid: integer
 * ```
 */
function OnGameEvent_player_chargedeployed(params);

/**
 * A public player chat.
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * teamonly: bool
 * userid: integer
 * text: string
 * ```
 */
function OnGameEvent_player_chat(params);

/**
 * A player changed his class.
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * userid: integer
 * class: string
 * ```
 */
function OnGameEvent_player_class(params);

/**
 * A new client has connected. This does NOT fire between level changes as the player is already
 * connected. Use player_spawn instead if you need to catch every player entity that is created.
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * name: string
 * index: integer
 * userid: integer
 * networkid: string
 * address: string
 * bot: integer
 * ```
 */
function OnGameEvent_player_connect(params);

/**
 * A new client connected.
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * name: string
 * index: integer
 * userid: integer
 * networkid: string
 * bot: integer
 * ```
 */
function OnGameEvent_player_connect_client(params);

/**
 * Fired when a player dies. This shows up in the kill feed.
 * Warning: This also fires when a Spy feigns death using the Dead Ringer. Make sure to check for this
 * case using if (params.death_flags & 32)!
 * Warning: `attacker`: If you are retrieving a handle from this, i.e. with GetPlayerFromUserID, ALWAYS
 * check if it's not null first! If the player died from the environment or NPCs, the attacker handle
 * will be null.
 * Note: `dominated`, `assister_dominated`, `revenge`, `assister_revenge`, `first_blood`, `feign_death`
 * are unused, check `death_flags` instead.
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * userid: integer
 * victim_entindex: integer
 * inflictor_entindex: integer
 * attacker: integer
 * weapon: string
 * weaponid: integer
 * damagebits: integer
 * customkill: integer
 * assister: integer
 * weapon_logclassname: string
 * stun_flags: integer
 * death_flags: integer
 * silent_kill: bool
 * playerpenetratecount: integer
 * assister_fallback: string
 * kill_streak_total: integer
 * kill_streak_wep: integer
 * kill_streak_assist: integer
 * kill_streak_victim: integer
 * ducks_streaked: integer
 * duck_streak_total: integer
 * duck_streak_assist: integer
 * duck_streak_victim: integer
 * rocket_jump: bool
 * weapon_def_index: integer
 * crit_type: integer
 * dominated: integer
 * assister_dominated: integer
 * revenge: integer
 * assister_revenge: integer
 * first_blood: bool
 * feign_death: bool
 * ```
 */
function OnGameEvent_player_death(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * userid: integer
 * ```
 */
function OnGameEvent_player_destroyed_pipebomb(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * attacker: integer
 * victim: integer
 * ```
 */
function OnGameEvent_player_directhit_stun(params);

/**
 * A client has disconnected. The player handle and script scope still exists when this event fires, as
 * it persists for a frame after disconnect.
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * userid: integer
 * reason: string
 * name: string
 * networkid: string
 * bot: integer
 * ```
 */
function OnGameEvent_player_disconnect(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * dominator: integer
 * dominated: integer
 * dominations: integer
 * ```
 */
function OnGameEvent_player_domination(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * userid: integer
 * object: integer
 * index: integer
 * ```
 */
function OnGameEvent_player_dropobject(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * player: integer
 * points: integer
 * ```
 */
function OnGameEvent_player_escort_score(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * patient: integer
 * healer: integer
 * amount: integer
 * ```
 */
function OnGameEvent_player_healed(params);

/**
 * Local player heals someone who called for medic.
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * userid: integer
 * ```
 */
function OnGameEvent_player_healedmediccall(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * amount: integer
 * entindex: integer
 * weapon_def_index: integer
 * ```
 */
function OnGameEvent_player_healonhit(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * entindex: integer
 * ```
 */
function OnGameEvent_player_highfive_cancel(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * entindex: integer
 * ```
 */
function OnGameEvent_player_highfive_start(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * initiator_entindex: integer
 * partner_entindex: integer
 * ```
 */
function OnGameEvent_player_highfive_success(params);

/**
 * Warning: `bonuseffect`: A value of 4 is no damage effect. 0 is crits!
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * userid: integer
 * health: integer
 * attacker: integer
 * damageamount: integer
 * custom: integer
 * showdisguisedcrit: bool
 * crit: bool
 * minicrit: bool
 * allseecrit: bool
 * weaponid: integer
 * bonuseffect: integer
 * ```
 */
function OnGameEvent_player_hurt(params);

/**
 * A player changed his name.
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * name: string
 * index: integer
 * userid: integer
 * networkid: string
 * bot: bool
 * ```
 */
function OnGameEvent_player_info(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * index: integer
 * ```
 */
function OnGameEvent_player_initial_spawn(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * userid: integer
 * medic_userid: integer
 * ```
 */
function OnGameEvent_player_invulned(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * attacker: integer
 * victim: integer
 * zone_id: integer
 * ```
 */
function OnGameEvent_player_killed_achievement_zone(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 */
function OnGameEvent_player_regenerate(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * pusher: integer
 * pushed: integer
 * ```
 */
function OnGameEvent_player_rocketpack_pushed(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * userid: integer
 * ownerid: integer
 * object: integer
 * sapperid: integer
 * ```
 */
function OnGameEvent_player_sapped_object(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * userid: integer
 * text: string
 * ```
 */
function OnGameEvent_player_say(params);

/**
 * Players scores changed.
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * userid: integer
 * kills: integer
 * deaths: integer
 * score: integer
 * ```
 */
function OnGameEvent_player_score(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * player: integer
 * delta: integer
 * ```
 */
function OnGameEvent_player_score_changed(params);

/**
 * Note: Not implemented.
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * userid: integer
 * weapon: integer
 * mode: integer
 * ```
 */
function OnGameEvent_player_shoot(params);

/**
 * This event will be sent once when the player entity is created, i.e. they joined the server or they
 * are loading in after a map change. In this case, team is equal to 0 (unassigned). Each time
 * afterwards, the event will only be fired when the player spawns alive on red or blue team. This is
 * also fired once when SourceTV is loaded in.
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * userid: integer
 * team: integer
 * class: integer
 * ```
 */
function OnGameEvent_player_spawn(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * owner: integer
 * target: integer
 * ```
 */
function OnGameEvent_player_stealsandvich(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * stunner: integer
 * victim: integer
 * victim_capping: bool
 * big_stun: bool
 * ```
 */
function OnGameEvent_player_stunned(params);

/**
 * Fired when player joins a team.
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * userid: integer
 * team: integer
 * oldteam: integer
 * disconnect: bool
 * autoteam: bool
 * silent: bool
 * name: string
 * ```
 */
function OnGameEvent_player_team(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * userid: integer
 * builderid: integer
 * dist: float
 * ```
 */
function OnGameEvent_player_teleported(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * userid: integer
 * ```
 */
function OnGameEvent_player_turned_to_ghost(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 */
function OnGameEvent_player_upgraded(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * userid: integer
 * object: integer
 * index: integer
 * isbuilder: bool
 * ```
 */
function OnGameEvent_player_upgradedobject(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * userid: integer
 * entity: integer
 * ```
 */
function OnGameEvent_player_use(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * player: integer
 * type: integer
 * time: float
 * ```
 */
function OnGameEvent_player_used_powerup_bottle(params);

/**
 * Fired when the player has items resupplied, i.e. when the player spawns or touches resupply
 * (func_regenerate).
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * userid: integer
 * ```
 */
function OnGameEvent_post_inventory_application(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * attacker: integer
 * victim: integer
 * weapon_def_index: integer
 * ```
 */
function OnGameEvent_projectile_direct_hit(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * attacker: integer
 * weapon_def_index: integer
 * num_hit: integer
 * num_direct_hit: integer
 * ```
 */
function OnGameEvent_projectile_removed(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 */
function OnGameEvent_pumpkin_lord_killed(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 */
function OnGameEvent_pumpkin_lord_summoned(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * panel_style: integer
 * winning_team: integer
 * winreason: integer
 * ```
 */
function OnGameEvent_pve_win_panel(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * owner: integer
 * scorer: integer
 * type: integer
 * completed: bool
 * quest_defindex: integer
 * ```
 */
function OnGameEvent_quest_progress(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * entindex: integer
 * ```
 */
function OnGameEvent_ragdoll_dissolved(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 */
function OnGameEvent_raid_spawn_mob(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 */
function OnGameEvent_raid_spawn_squad(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * player: integer
 * method: integer
 * amount: integer
 * ```
 */
function OnGameEvent_rd_player_score_points(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * entindex: integer
 * impulse_x: float
 * impulse_y: float
 * impulse_z: float
 * ```
 */
function OnGameEvent_rd_robot_impact(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * userid: integer
 * victim_entindex: integer
 * inflictor_entindex: integer
 * attacker: integer
 * weapon: string
 * weaponid: integer
 * damagebits: integer
 * customkill: integer
 * weapon_logclassname: string
 * ```
 */
function OnGameEvent_rd_robot_killed(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 */
function OnGameEvent_recalculate_holidays(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 */
function OnGameEvent_recalculate_truce(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * map_index: integer
 * vote: integer
 * ```
 */
function OnGameEvent_rematch_failed_to_create(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * player: integer
 * ```
 */
function OnGameEvent_remove_nemesis_relationships(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 */
function OnGameEvent_replay_endrecord(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 */
function OnGameEvent_replay_replaysavailable(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * error: string
 * ```
 */
function OnGameEvent_replay_servererror(params);

/**
 * Sent when the server begins recording, or when a client first connects - only sent once per
 * recording session.
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * sn: string
 * di: integer
 * cb: integer
 * st: integer
 * ```
 */
function OnGameEvent_replay_sessioninfo(params);

/**
 * Sent when the server begins recording - only used to display UI.
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 */
function OnGameEvent_replay_startrecord(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * reviver: integer
 * ghost: integer
 * ```
 */
function OnGameEvent_respawn_ghost(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * entindex: integer
 * ```
 */
function OnGameEvent_revive_player_complete(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * entindex: integer
 * marker_entindex: integer
 * ```
 */
function OnGameEvent_revive_player_notify(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * entindex: integer
 * ```
 */
function OnGameEvent_revive_player_stopped(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * userid: integer
 * playsound: bool
 * ```
 */
function OnGameEvent_rocket_jump(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * userid: integer
 * ```
 */
function OnGameEvent_rocket_jump_landed(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * userid: integer
 * ```
 */
function OnGameEvent_rocketpack_landed(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * userid: integer
 * playsound: bool
 * ```
 */
function OnGameEvent_rocketpack_launch(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * winner: integer
 * reason: integer
 * message: string
 * ```
 */
function OnGameEvent_round_end(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * timelimit: integer
 * fraglimit: integer
 * objective: string
 * ```
 */
function OnGameEvent_round_start(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * winner: integer
 * winner_rps: integer
 * loser: integer
 * loser_rps: integer
 * ```
 */
function OnGameEvent_rps_taunt_event(params);

/**
 * Fired when round resets due to mp_restartgame.
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 */
function OnGameEvent_scorestats_accumulated_reset(params);

/**
 * Fired right before map entities are cleaned up for a round restart.
 * This event is not fired in Mann Vs Machine mode. For MvM, use recalculate_holidays and check if
 * GetRoundState() == 3 is true, which indicates a mission reset.
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 */
function OnGameEvent_scorestats_accumulated_update(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * scout_id: integer
 * target_id: integer
 * ```
 */
function OnGameEvent_scout_grand_slam(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * index: integer
 * ```
 */
function OnGameEvent_sentry_on_go_active(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * name: string
 * userid: integer
 * networkid: string
 * ip: string
 * duration: string
 * by: string
 * kicked: bool
 * ```
 */
function OnGameEvent_server_addban(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * levelname: string
 * ```
 */
function OnGameEvent_server_changelevel_failed(params);

/**
 * A server console var has changed.
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * cvarname: string
 * cvarvalue: string
 * ```
 */
function OnGameEvent_server_cvar(params);

/**
 * A generic server message.
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * text: string
 * ```
 */
function OnGameEvent_server_message(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * networkid: string
 * ip: string
 * by: string
 * ```
 */
function OnGameEvent_server_removeban(params);

/**
 * Server shut down.
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * reason: string
 * ```
 */
function OnGameEvent_server_shutdown(params);

/**
 * Send once a server starts.
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * hostname: string
 * address: string
 * ip: integer
 * port: integer
 * game: string
 * mapname: string
 * maxplayers: integer
 * os: string
 * dedicated: bool
 * password: bool
 * ```
 */
function OnGameEvent_server_spawn(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * success: bool
 * ```
 */
function OnGameEvent_show_match_summary(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * show: bool
 * ```
 */
function OnGameEvent_show_vs_panel(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 */
function OnGameEvent_single_player_death(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * player: integer
 * ```
 */
function OnGameEvent_skeleton_killed_quest(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * player: integer
 * ```
 */
function OnGameEvent_skeleton_king_killed_quest(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * userid: integer
 * victim_entindex: integer
 * inflictor_entindex: integer
 * attacker: integer
 * weapon: string
 * weaponid: integer
 * damagebits: integer
 * customkill: integer
 * assister: integer
 * weapon_logclassname: string
 * stun_flags: integer
 * death_flags: integer
 * silent_kill: bool
 * assister_fallback: string
 * ```
 */
function OnGameEvent_slap_notice(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * player: integer
 * ```
 */
function OnGameEvent_special_score(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 */
function OnGameEvent_spy_pda_reset(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 */
function OnGameEvent_stats_resetround(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * userid: integer
 * playsound: bool
 * ```
 */
function OnGameEvent_sticky_jump(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * userid: integer
 * ```
 */
function OnGameEvent_sticky_jump_landed(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * player: integer
 * ```
 */
function OnGameEvent_tagged_player_as_it(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * amount: integer
 * total: integer
 * ```
 */
function OnGameEvent_take_armor(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * amount: integer
 * total: integer
 * ```
 */
function OnGameEvent_take_health(params);

/**
 * Info about team.
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * teamid: integer
 * teamname: string
 * ```
 */
function OnGameEvent_team_info(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * killer: integer
 * victim: integer
 * ```
 */
function OnGameEvent_team_leader_killed(params);

/**
 * Team score changed.
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * teamid: integer
 * score: integer
 * ```
 */
function OnGameEvent_team_score(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * alert_type: integer
 * ```
 */
function OnGameEvent_teamplay_alert(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * team: integer
 * sound: string
 * additional_flags: integer
 * player: integer
 * ```
 */
function OnGameEvent_teamplay_broadcast_audio(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * cp: integer
 * cpname: string
 * blocker: integer
 * victim: integer
 * ```
 */
function OnGameEvent_teamplay_capture_blocked(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * cp: integer
 * cpname: string
 * time_remaining: float
 * ```
 */
function OnGameEvent_teamplay_capture_broken(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * player: integer
 * carrier: integer
 * eventtype: integer
 * home: integer
 * team: integer
 * ```
 */
function OnGameEvent_teamplay_flag_event(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * reason: string
 * ```
 */
function OnGameEvent_teamplay_game_over(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * seconds: integer
 * ```
 */
function OnGameEvent_teamplay_map_time_remaining(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 */
function OnGameEvent_teamplay_overtime_begin(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 */
function OnGameEvent_teamplay_overtime_end(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * cp: integer
 * cpname: string
 * team: integer
 * cappers: string
 * ```
 */
function OnGameEvent_teamplay_point_captured(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * cp: integer
 * cpname: string
 * team: integer
 * ```
 */
function OnGameEvent_teamplay_point_locked(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * cp: integer
 * cpname: string
 * team: integer
 * capteam: integer
 * cappers: string
 * captime: float
 * ```
 */
function OnGameEvent_teamplay_point_startcapture(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * cp: integer
 * cpname: string
 * team: integer
 * ```
 */
function OnGameEvent_teamplay_point_unlocked(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * time: integer
 * ```
 */
function OnGameEvent_teamplay_pre_round_time_left(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 */
function OnGameEvent_teamplay_ready_restart(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 */
function OnGameEvent_teamplay_restart_round(params);

/**
 * Called when round is active, players can move.
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 */
function OnGameEvent_teamplay_round_active(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * seconds: integer
 * ```
 */
function OnGameEvent_teamplay_round_restart_seconds(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * round: string
 * ```
 */
function OnGameEvent_teamplay_round_selected(params);

/**
 * Round restart.
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * full_reset: bool
 * ```
 */
function OnGameEvent_teamplay_round_start(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * team: integer
 * winreason: integer
 * flagcaplimit: integer
 * full_round: integer
 * round_time: float
 * losing_team_num_caps: integer
 * was_sudden_death: integer
 * ```
 */
function OnGameEvent_teamplay_round_win(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 */
function OnGameEvent_teamplay_setup_finished(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 */
function OnGameEvent_teamplay_suddendeath_begin(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 */
function OnGameEvent_teamplay_suddendeath_end(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * team: integer
 * ```
 */
function OnGameEvent_teamplay_team_ready(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * player: integer
 * team: integer
 * ```
 */
function OnGameEvent_teamplay_teambalanced_player(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * time_remaining: integer
 * ```
 */
function OnGameEvent_teamplay_timer_flash(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * timer: integer
 * seconds_added: integer
 * ```
 */
function OnGameEvent_teamplay_timer_time_added(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 */
function OnGameEvent_teamplay_waiting_abouttoend(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 */
function OnGameEvent_teamplay_waiting_begins(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 */
function OnGameEvent_teamplay_waiting_ends(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * panel_style: integer
 * winning_team: integer
 * winreason: integer
 * cappers: string
 * flagcaplimit: integer
 * blue_score: integer
 * red_score: integer
 * blue_score_prev: integer
 * red_score_prev: integer
 * round_complete: integer
 * rounds_remaining: integer
 * player_1: integer
 * player_1_points: integer
 * player_2: integer
 * player_2_points: integer
 * player_3: integer
 * player_3_points: integer
 * killstreak_player_1: integer
 * killstreak_player_1_count: integer
 * game_over: integer
 * ```
 */
function OnGameEvent_teamplay_win_panel(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 */
function OnGameEvent_teams_changed(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * reason: string
 * ```
 */
function OnGameEvent_tf_game_over(params);

/**
 * Note: Unused and not implemented.
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * seconds: integer
 * ```
 */
function OnGameEvent_tf_map_time_remaining(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * userid: integer
 * victim_entindex: integer
 * inflictor_entindex: integer
 * attacker: integer
 * weapon: string
 * weaponid: integer
 * damagebits: integer
 * customkill: integer
 * assister: integer
 * weapon_logclassname: string
 * stun_flags: integer
 * death_flags: integer
 * silent_kill: bool
 * assister_fallback: string
 * totalhits: integer
 * ```
 */
function OnGameEvent_throwable_hit(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 */
function OnGameEvent_tournament_enablecountdown(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * userid: integer
 * namechange: bool
 * readystate: integer
 * newname: string
 * ```
 */
function OnGameEvent_tournament_stateupdate(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * next_map: string
 * map: string
 * text: string
 * ```
 */
function OnGameEvent_training_complete(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * path: string
 * ```
 */
function OnGameEvent_upgrades_file_changed(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * vote_option: integer
 * team: integer
 * entityid: integer
 * voteidx: integer
 * ```
 */
function OnGameEvent_vote_cast(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 */
function OnGameEvent_vote_ended(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * count: integer
 * option1: string
 * option2: string
 * option3: string
 * option4: string
 * option5: string
 * voteidx: integer
 * ```
 */
function OnGameEvent_vote_options(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * class: string
 * entindex: integer
 * owner_entindex: integer
 * ```
 */
function OnGameEvent_weapon_equipped(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * delay: float
 * ```
 */
function OnGameEvent_winlimit_changed(params);


// ==================== Clientside ====================

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 */
function OnGameEvent_spec_target_updated(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * killer: integer
 * ```
 */
function OnGameEvent_show_freezepanel(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 */
function OnGameEvent_hide_freezepanel(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 */
function OnGameEvent_freezecam_started(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 */
function OnGameEvent_controlpoint_initialized(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * index: integer
 * time: float
 * ```
 */
function OnGameEvent_controlpoint_unlock_updated(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * index: integer
 * time: float
 * ```
 */
function OnGameEvent_controlpoint_timer_updated(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * team: integer
 * speed: integer
 * players: integer
 * ```
 */
function OnGameEvent_escort_speed(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * team: integer
 * progress: float
 * reset: bool
 * ```
 */
function OnGameEvent_escort_progress(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * team: integer
 * recedetime: float
 * ```
 */
function OnGameEvent_escort_recede(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * vote_option1: integer
 * vote_option2: integer
 * vote_option3: integer
 * vote_option4: integer
 * vote_option5: integer
 * potentialVotes: integer
 * voteidx: integer
 * ```
 */
function OnGameEvent_vote_changed(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 */
function OnGameEvent_gameui_activated(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 */
function OnGameEvent_gameui_hidden(params);

/**
 * Send when new map is completely loaded.
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * mapname: string
 * ```
 */
function OnGameEvent_game_newmap(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * blocker: integer
 * victim: integer
 * ```
 */
function OnGameEvent_items_acknowledged(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 */
function OnGameEvent_store_pricesheet_updated(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 */
function OnGameEvent_cart_updated(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 */
function OnGameEvent_inventory_updated(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * oldmode: integer
 * newmode: integer
 * obs_target: integer
 * ```
 */
function OnGameEvent_hltv_changed_mode(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * mode: integer
 * old_target: integer
 * obs_target: integer
 * ```
 */
function OnGameEvent_hltv_changed_target(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * team: integer
 * voteidx: integer
 * ```
 */
function OnGameEvent_vote_failed(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * issue: string
 * param1: string
 * team: integer
 * initiator: integer
 * voteidx: integer
 * ```
 */
function OnGameEvent_vote_started(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * details: string
 * param1: string
 * team: integer
 * voteidx: integer
 * ```
 */
function OnGameEvent_vote_passed(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 */
function OnGameEvent_replay_saved(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * views: integer
 * likes: integer
 * favorited: integer
 * ```
 */
function OnGameEvent_replay_youtube_stats(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * entindex: integer
 * ```
 */
function OnGameEvent_base_player_teleported(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 */
function OnGameEvent_browse_replays(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 */
function OnGameEvent_entered_performance_mode(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * building_type: integer
 * object_mode: integer
 * remove: integer
 * ```
 */
function OnGameEvent_building_info_changed(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * target_index: integer
 * x: float
 * y: float
 * z: float
 * ```
 */
function OnGameEvent_scout_slamdoll_landed(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 */
function OnGameEvent_localplayer_changeteam(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 */
function OnGameEvent_localplayer_changeclass(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 */
function OnGameEvent_localplayer_becameobserver(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * disguised: bool
 * ```
 */
function OnGameEvent_localplayer_changedisguise(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * object: integer
 * object_mode: integer
 * index: integer
 * ```
 */
function OnGameEvent_localplayer_builtobject(params);

/**
 * Local player has full medic charge.
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 */
function OnGameEvent_localplayer_chargeready(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 */
function OnGameEvent_localplayer_pickup_weapon(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 */
function OnGameEvent_localplayer_respawn(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * score: integer
 * ```
 */
function OnGameEvent_localplayer_score_changed(params);

/**
 * Local player minigun winddown.
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 */
function OnGameEvent_localplayer_winddown(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * old_value: integer
 * new_value: integer
 * ```
 */
function OnGameEvent_player_account_changed(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * amount: integer
 * ```
 */
function OnGameEvent_localplayer_healed(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * currency: integer
 * ```
 */
function OnGameEvent_player_currency_changed(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * userid: integer
 * ```
 */
function OnGameEvent_player_calledformedic(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * medic: integer
 * ```
 */
function OnGameEvent_player_healedbymedic(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * pinned: integer
 * ```
 */
function OnGameEvent_player_pinned(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * id: integer
 * ```
 */
function OnGameEvent_hide_annotation(params);

/**
 * Warning: `visibilityBitfield`: This was only intended for supporting 32 players, players above that
 * index are not considered.
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * worldPosX: float
 * worldPosY: float
 * worldPosZ: float
 * worldNormalX: float
 * worldNormalY: float
 * worldNormalZ: float
 * id: integer
 * text: string
 * lifetime: float
 * visibilityBitfield: integer
 * follow_entindex: integer
 * show_distance: bool
 * play_sound: string
 * show_effect: bool
 * ```
 */
function OnGameEvent_show_annotation(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * points: integer
 * player_entindex: integer
 * source_entindex: integer
 * ```
 */
function OnGameEvent_player_bonuspoints(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * points: integer
 * team: integer
 * method: integer
 * ```
 */
function OnGameEvent_rd_team_points_changed(params);

/**
 * For prediction.
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * quest_item_id_low: integer
 * quest_item_id_hi: integer
 * quest_objective_id: integer
 * scorer_user_id: integer
 * ```
 */
function OnGameEvent_quest_objective_completed(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 */
function OnGameEvent_quest_map_data_changed(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * request: integer
 * msg: string
 * ```
 */
function OnGameEvent_quest_request(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * request: integer
 * success: bool
 * msg: string
 * ```
 */
function OnGameEvent_quest_response(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * state: integer
 * ```
 */
function OnGameEvent_quest_turn_in_state(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 */
function OnGameEvent_questlog_opened(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 */
function OnGameEvent_lobby_updated(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 */
function OnGameEvent_match_invites_updated(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * show: bool
 * ```
 */
function OnGameEvent_show_class_layout(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * player: integer
 * message: integer
 * ```
 */
function OnGameEvent_arena_player_notification(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * attacker: integer
 * victim: integer
 * assister: integer
 * ```
 */
function OnGameEvent_mainmenu_stabilized(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * forceupload: bool
 * ```
 */
function OnGameEvent_player_stats_updated(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * player: integer
 * ```
 */
function OnGameEvent_player_mvp(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * steamid: string
 * text: string
 * type: integer
 * ```
 */
function OnGameEvent_party_chat(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * steamid: string
 * ```
 */
function OnGameEvent_party_member_join(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * steamid: string
 * ```
 */
function OnGameEvent_party_member_leave(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 */
function OnGameEvent_party_criteria_changed(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 */
function OnGameEvent_party_invites_changed(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 */
function OnGameEvent_party_pref_changed(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * matchgroup: integer
 * ```
 */
function OnGameEvent_party_queue_state_changed(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 */
function OnGameEvent_party_updated(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 */
function OnGameEvent_playing_commentary(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * achievement: integer
 * ```
 */
function OnGameEvent_achievement_earned_local(params);

/**
 * Fired when achievements/stats are downloaded from Steam or XBox Live.
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 */
function OnGameEvent_user_data_downloaded(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 */
function OnGameEvent_econ_inventory_connected(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 */
function OnGameEvent_gc_lost_session(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 */
function OnGameEvent_gc_new_session(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * hintmessage: string
 * ```
 */
function OnGameEvent_player_hintmessage(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * time: integer
 * ```
 */
function OnGameEvent_restart_timer_time(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 */
function OnGameEvent_teamplay_update_timer(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * reason: integer
 * ```
 */
function OnGameEvent_teamplay_round_stalemate(params);

/**
 * Sent when a player is ignited by a pyro who is being invulned, only to the medic who's doing the
 * invulning.
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * pyro_entindex: integer
 * victim_entindex: integer
 * medic_entindex: integer
 * ```
 */
function OnGameEvent_player_ignited_inv(params);

/**
 * Sent when a player is ignited, only to the two players involved.
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * pyro_entindex: integer
 * victim_entindex: integer
 * weaponid: integer
 * ```
 */
function OnGameEvent_player_ignited(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * amount: integer
 * type: integer
 * ```
 */
function OnGameEvent_player_damaged(params);

/**
 * Sent when a player is jarated, only to the two players involved.
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * thrower_entindex: integer
 * victim_entindex: integer
 * ```
 */
function OnGameEvent_player_jarated(params);

/**
 * Sent when a player is jarated, only to the two players involved.
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * thrower_entindex: integer
 * victim_entindex: integer
 * ```
 */
function OnGameEvent_player_jarated_fade(params);

/**
 * Sent when a player is jarated, only to the two players involved.
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * attacker_entindex: integer
 * blocker_entindex: integer
 * ```
 */
function OnGameEvent_player_shield_blocked(params);

/**
 * Sent when a burning player is extinguished by a medic.
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * victim: integer
 * healer: integer
 * itemdefindex: integer
 * ```
 */
function OnGameEvent_player_extinguished(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * damage: integer
 * ```
 */
function OnGameEvent_player_damage_dodged(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * userid: integer
 * entindex: integer
 * ```
 */
function OnGameEvent_flagstatus_update(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * player: integer
 * ```
 */
function OnGameEvent_air_dash(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * player: integer
 * ```
 */
function OnGameEvent_landed(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * type: integer
 * defindex: integer
 * created: bool
 * deleted: bool
 * erase_history: bool
 * ```
 */
function OnGameEvent_vote_maps_changed(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 */
function OnGameEvent_schema_updated(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 */
function OnGameEvent_rd_rules_state_changed(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * level: integer
 * ```
 */
function OnGameEvent_duck_xp_level_up(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * index: integer
 * object: integer
 * ```
 */
function OnGameEvent_update_status_item(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * index: integer
 * ```
 */
function OnGameEvent_parachute_deploy(params);

/**
 * @suggestion {table}
 * @type {function}
 * @param {table} params
 * ```sqDoc
 * index: integer
 * ```
 */
function OnGameEvent_parachute_holster(params);