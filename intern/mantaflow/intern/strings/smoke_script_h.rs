//! Smoke/gas Python script fragments (variables, alloc, noise, step, load/save, standalone).
//! Write-only conversion; not built or tested (standing order).
pub const ORIGINAL_PATH: &str = "intern/mantaflow/intern/strings/smoke_script.h";
pub const ORIGINAL_LINES: u32 = 598;
pub const STATUS: &str = "written";
use std::collections::HashMap;
pub const SMOKE_VARIABLES: &str = r#"
mantaMsg('Smoke variables low')
preconditioner_s$ID$    = PcMGStatic
using_colors_s$ID$      = $USING_COLORS$
using_heat_s$ID$        = $USING_HEAT$
using_fire_s$ID$        = $USING_FIRE$
using_noise_s$ID$       = $USING_NOISE$
vorticity_s$ID$         = $VORTICITY$
buoyancy_dens_s$ID$     = float($BUOYANCY_ALPHA$) / float($FLUID_DOMAIN_SIZE$)
buoyancy_heat_s$ID$     = float($BUOYANCY_BETA$) / float($FLUID_DOMAIN_SIZE$)
dissolveSpeed_s$ID$     = $DISSOLVE_SPEED$
using_logdissolve_s$ID$ = $USING_LOG_DISSOLVE$
using_dissolve_s$ID$    = $USING_DISSOLVE$
flameVorticity_s$ID$    = $FLAME_VORTICITY$
burningRate_s$ID$       = $BURNING_RATE$
flameSmoke_s$ID$        = $FLAME_SMOKE$
ignitionTemp_s$ID$      = $IGNITION_TEMP$
maxTemp_s$ID$           = $MAX_TEMP$
flameSmokeColor_s$ID$   = vec3($FLAME_SMOKE_COLOR_X$,$FLAME_SMOKE_COLOR_Y$,$FLAME_SMOKE_COLOR_Z$)
"#;
pub const SMOKE_VARIABLES_NOISE: &str = r#"
mantaMsg('Smoke variables noise')
wltStrength_s$ID$ = $WLT_STR$
uvs_s$ID$         = 2
uvs_offset_s$ID$  = vec3($MIN_RESX$, $MIN_RESY$, $MIN_RESZ$)
octaves_s$ID$     = int(math.log(upres_sn$ID$) / math.log(2.0) + 0.5) if (upres_sn$ID$ > 1) else 1
"#;
pub const SMOKE_WAVELET_NOISE: &str = r#"
# wavelet noise params
wltnoise_sn$ID$.posScale = vec3(int($BASE_RESX$), int($BASE_RESY$), int($BASE_RESZ$)) * (1. / $NOISE_POSSCALE$)
wltnoise_sn$ID$.timeAnim = $NOISE_TIMEANIM$
"#;
pub const SMOKE_WITH_HEAT: &str = r#"
using_heat_s$ID$ = True
"#;
pub const SMOKE_WITH_COLORS: &str = r#"
using_colors_s$ID$ = True
"#;
pub const SMOKE_WITH_FIRE: &str = r#"
using_fire_s$ID$ = True
"#;
pub const SMOKE_ALLOC: &str = r#"
mantaMsg('Smoke alloc')
shadow_s$ID$     = s$ID$.create(RealGrid, name='$NAME_SHADOW$', sparse=False)
emission_s$ID$   = s$ID$.create(RealGrid, name='$NAME_EMISSION$', sparse=True)
emissionIn_s$ID$ = s$ID$.create(RealGrid, name='$NAME_EMISSIONIN$')
density_s$ID$    = s$ID$.create(RealGrid, name='$NAME_DENSITY$', sparse=True)
densityIn_s$ID$  = s$ID$.create(RealGrid, name='$NAME_DENSITYIN$', sparse=True)
heat_s$ID$       = None # allocated dynamically
heatIn_s$ID$     = None
flame_s$ID$      = None
fuel_s$ID$       = None
react_s$ID$      = None
fuelIn_s$ID$     = None
reactIn_s$ID$    = None
color_r_s$ID$    = None
color_g_s$ID$    = None
color_b_s$ID$    = None
color_r_in_s$ID$ = None
color_g_in_s$ID$ = None
color_b_in_s$ID$ = None

# Set some initial values
shadow_s$ID$.setConst(-1)

# Keep track of important objects in dict to load them later on
smoke_data_dict_final_s$ID$ = { 'density' : density_s$ID$, 'shadow' : shadow_s$ID$ }
smoke_data_dict_resume_s$ID$ = { 'densityIn' : densityIn_s$ID$, 'emission' : emission_s$ID$ }
"#;
pub const SMOKE_ALLOC_NOISE: &str = r#"
mantaMsg('Smoke alloc noise')
vel_sn$ID$        = sn$ID$.create(MACGrid, name='$NAME_VELOCITY_NOISE$')
density_sn$ID$    = sn$ID$.create(RealGrid, name='$NAME_DENSITY_NOISE$', sparse=True)
phiIn_sn$ID$      = sn$ID$.create(LevelsetGrid, name='$NAME_PHIIN_NOISE$')
phiOut_sn$ID$     = sn$ID$.create(LevelsetGrid, name='$NAME_PHIOUT_NOISE$')
phiObs_sn$ID$     = sn$ID$.create(LevelsetGrid, name='$NAME_PHIOBS_NOISE$')
flags_sn$ID$      = sn$ID$.create(FlagGrid, name='$NAME_FLAGS_NOISE$')
tmpIn_sn$ID$      = sn$ID$.create(RealGrid, name='$NAME_TMPIN_NOISE$')
emissionIn_sn$ID$ = sn$ID$.create(RealGrid, name='$NAME_EMISSIONIN_NOISE$')
energy_s$ID$      = s$ID$.create(RealGrid, name='$NAME_ENERGY$')
tmpFlags_s$ID$    = s$ID$.create(FlagGrid, name='$NAME_TMPFLAGS$')
texture_u_s$ID$   = s$ID$.create(RealGrid, name='$NAME_TEXTURE_U$')
texture_v_s$ID$   = s$ID$.create(RealGrid, name='$NAME_TEXTURE_V$')
texture_w_s$ID$   = s$ID$.create(RealGrid, name='$NAME_TEXTURE_W$')
texture_u2_s$ID$  = s$ID$.create(RealGrid, name='$NAME_TEXTURE_U2$')
texture_v2_s$ID$  = s$ID$.create(RealGrid, name='$NAME_TEXTURE_V2$')
texture_w2_s$ID$  = s$ID$.create(RealGrid, name='$NAME_TEXTURE_W2$')
flame_sn$ID$      = None
fuel_sn$ID$       = None
react_sn$ID$      = None
color_r_sn$ID$    = None
color_g_sn$ID$    = None
color_b_sn$ID$    = None
wltnoise_sn$ID$   = sn$ID$.create(NoiseField, fixedSeed=265, loadFromFile=True)

mantaMsg('Initializing UV Grids')
uvGrid0_s$ID$ = s$ID$.create(VecGrid, name='$NAME_UV0$', sparse=False)
uvGrid1_s$ID$ = s$ID$.create(VecGrid, name='$NAME_UV1$', sparse=False)
resetUvGrid(target=uvGrid0_s$ID$, offset=uvs_offset_s$ID$)
resetUvGrid(target=uvGrid1_s$ID$, offset=uvs_offset_s$ID$)

# Sync UV and texture grids
copyVec3ToReal(source=uvGrid0_s$ID$, targetX=texture_u_s$ID$, targetY=texture_v_s$ID$, targetZ=texture_w_s$ID$)
copyVec3ToReal(source=uvGrid1_s$ID$, targetX=texture_u2_s$ID$, targetY=texture_v2_s$ID$, targetZ=texture_w2_s$ID$)

# Keep track of important objects in dict to load them later on
smoke_noise_dict_final_s$ID$ = { 'density_noise' : density_sn$ID$ }
smoke_noise_dict_resume_s$ID$ = { 'uv0_noise' : uvGrid0_s$ID$, 'uv1_noise' : uvGrid1_s$ID$ }
"#;
pub const SMOKE_ALLOC_COLORS: &str = r#"
# Sanity check, clear grids first
if 'color_r_s$ID$' in globals(): del color_r_s$ID$
if 'color_g_s$ID$' in globals(): del color_g_s$ID$
if 'color_b_s$ID$' in globals(): del color_b_s$ID$

mantaMsg('Allocating colors')
color_r_s$ID$    = s$ID$.create(RealGrid, name='$NAME_COLORR$', sparse=True)
color_g_s$ID$    = s$ID$.create(RealGrid, name='$NAME_COLORG$', sparse=True)
color_b_s$ID$    = s$ID$.create(RealGrid, name='$NAME_COLORB$', sparse=True)
color_r_in_s$ID$ = s$ID$.create(RealGrid, name='$NAME_COLORRIN$', sparse=True)
color_g_in_s$ID$ = s$ID$.create(RealGrid, name='$NAME_COLORGIN$', sparse=True)
color_b_in_s$ID$ = s$ID$.create(RealGrid, name='$NAME_COLORBIN$', sparse=True)

# Add objects to dict to load them later on
if 'smoke_data_dict_final_s$ID$' in globals():
    smoke_data_dict_final_s$ID$.update(color_r=color_r_s$ID$, color_g=color_g_s$ID$, color_b=color_b_s$ID$)
if 'smoke_data_dict_resume_s$ID$' in globals():
    smoke_data_dict_resume_s$ID$.update(color_r_in=color_r_in_s$ID$, color_g_in=color_g_in_s$ID$, color_b_in=color_b_in_s$ID$)
"#;
pub const SMOKE_ALLOC_COLORS_NOISE: &str = r#"
# Sanity check, clear grids first
if 'color_r_sn$ID$' in globals(): del color_r_sn$ID$
if 'color_g_sn$ID$' in globals(): del color_g_sn$ID$
if 'color_b_sn$ID$' in globals(): del color_b_sn$ID$

mantaMsg('Allocating colors noise')
color_r_sn$ID$ = sn$ID$.create(RealGrid, name='$NAME_COLORR_NOISE$', sparse=True)
color_g_sn$ID$ = sn$ID$.create(RealGrid, name='$NAME_COLORG_NOISE$', sparse=True)
color_b_sn$ID$ = sn$ID$.create(RealGrid, name='$NAME_COLORB_NOISE$', sparse=True)

# Add objects to dict to load them later on
if 'smoke_noise_dict_final_s$ID$' in globals():
    smoke_noise_dict_final_s$ID$.update(color_r_noise=color_r_sn$ID$, color_g_noise=color_g_sn$ID$, color_b_noise=color_b_sn$ID$)
"#;
pub const SMOKE_INIT_COLORS: &str = r#"
mantaMsg('Initializing colors')
color_r_s$ID$.copyFrom(density_s$ID$) 
color_r_s$ID$.multConst($COLOR_R$) 
color_g_s$ID$.copyFrom(density_s$ID$) 
color_g_s$ID$.multConst($COLOR_G$) 
color_b_s$ID$.copyFrom(density_s$ID$) 
color_b_s$ID$.multConst($COLOR_B$)
"#;
pub const SMOKE_INIT_COLORS_NOISE: &str = r#"
mantaMsg('Initializing colors noise')
color_r_sn$ID$.copyFrom(density_sn$ID$) 
color_r_sn$ID$.multConst($COLOR_R$) 
color_g_sn$ID$.copyFrom(density_sn$ID$) 
color_g_sn$ID$.multConst($COLOR_G$) 
color_b_sn$ID$.copyFrom(density_sn$ID$) 
color_b_sn$ID$.multConst($COLOR_B$)
"#;
pub const SMOKE_ALLOC_HEAT: &str = r#"
# Sanity check, clear grids first
if 'heat_s$ID$' in globals(): del heat_s$ID$
if 'heatIn_s$ID$' in globals(): del heatIn_s$ID$

mantaMsg('Allocating heat')
heat_s$ID$   = s$ID$.create(RealGrid, name='$NAME_TEMPERATURE$', sparse=True)
heatIn_s$ID$ = s$ID$.create(RealGrid, name='$NAME_TEMPERATUREIN$', sparse=True)

# Add objects to dict to load them later on
if 'smoke_data_dict_final_s$ID$' in globals():
    smoke_data_dict_final_s$ID$.update(heat=heat_s$ID$)
if 'smoke_data_dict_resume_s$ID$' in globals():
    smoke_data_dict_resume_s$ID$.update(heatIn=heatIn_s$ID$)
"#;
pub const SMOKE_ALLOC_FIRE: &str = r#"
# Sanity check, clear grids first
if 'flame_s$ID$' in globals(): del flame_s$ID$
if 'fuel_s$ID$' in globals(): del fuel_s$ID$
if 'react_s$ID$' in globals(): del react_s$ID$
if 'fuelIn_s$ID$' in globals(): del fuelIn_s$ID$
if 'reactIn_s$ID$' in globals(): del reactIn_s$ID$

mantaMsg('Allocating fire')
flame_s$ID$   = s$ID$.create(RealGrid, name='$NAME_FLAME$', sparse=True)
fuel_s$ID$    = s$ID$.create(RealGrid, name='$NAME_FUEL$', sparse=True)
react_s$ID$   = s$ID$.create(RealGrid, name='$NAME_REACT$', sparse=True)
fuelIn_s$ID$  = s$ID$.create(RealGrid, name='$NAME_FUELIN$', sparse=True)
reactIn_s$ID$ = s$ID$.create(RealGrid, name='$NAME_REACTIN$', sparse=True)

# Add objects to dict to load them later on
if 'smoke_data_dict_final_s$ID$' in globals():
    smoke_data_dict_final_s$ID$.update(flame=flame_s$ID$)
if 'smoke_data_dict_resume_s$ID$' in globals():
    smoke_data_dict_resume_s$ID$.update(fuel=fuel_s$ID$, react=react_s$ID$, fuelIn=fuelIn_s$ID$, reactIn=reactIn_s$ID$)
"#;
pub const SMOKE_ALLOC_FIRE_NOISE: &str = r#"
# Sanity check, clear grids first
if 'flame_sn$ID$' in globals(): del flame_sn$ID$
if 'fuel_sn$ID$' in globals(): del fuel_sn$ID$
if 'react_sn$ID$' in globals(): del react_sn$ID$

mantaMsg('Allocating fire noise')
flame_sn$ID$ = sn$ID$.create(RealGrid, name='$NAME_FLAME_NOISE$', sparse=True)
fuel_sn$ID$  = sn$ID$.create(RealGrid, name='$NAME_FUEL_NOISE$', sparse=True)
react_sn$ID$ = sn$ID$.create(RealGrid, name='$NAME_REACT_NOISE$', sparse=True)

# Add objects to dict to load them later on
if 'smoke_noise_dict_final_s$ID$' in globals():
    smoke_noise_dict_final_s$ID$.update(flame_noise=flame_sn$ID$)
if 'smoke_noise_dict_resume_s$ID$' in globals():
    smoke_noise_dict_resume_s$ID$.update(fuel_noise=fuel_sn$ID$, react_noise=react_sn$ID$)
"#;
pub const SMOKE_ADAPTIVE_STEP: &str = r#"
def smoke_adaptive_step_$ID$(framenr):
    mantaMsg('Manta step, frame ' + str(framenr))
    s$ID$.frame = framenr
    
    fluid_pre_step_$ID$()
    
    flags_s$ID$.initDomain(boundaryWidth=0, phiWalls=phiObs_s$ID$, outflow=boundConditions_s$ID$)
    
    if using_obstacle_s$ID$:
        mantaMsg('Extrapolating object velocity')
        # ensure velocities inside of obs object, slightly add obvels outside of obs object
        # extrapolate with phiObsIn before joining (static) phiObsSIn grid to prevent flows into static obs
        extrapolateVec3Simple(vel=obvelC_s$ID$, phi=phiObsIn_s$ID$, distance=6, inside=True)
        extrapolateVec3Simple(vel=obvelC_s$ID$, phi=phiObsIn_s$ID$, distance=3, inside=False)
        resampleVec3ToMac(source=obvelC_s$ID$, target=obvel_s$ID$)
        
        mantaMsg('Initializing obstacle levelset')
        phiObsIn_s$ID$.join(phiObsSIn_s$ID$) # Join static obstacle map
        phiObsIn_s$ID$.floodFill(boundaryWidth=1)
        extrapolateLsSimple(phi=phiObsIn_s$ID$, distance=6, inside=True)
        extrapolateLsSimple(phi=phiObsIn_s$ID$, distance=3, inside=False)
        phiObs_s$ID$.join(phiObsIn_s$ID$)
        
        # Additional sanity check: fill holes in phiObs which can result after joining with phiObsIn
        phiObs_s$ID$.floodFill(boundaryWidth=1)
        extrapolateLsSimple(phi=phiObs_s$ID$, distance=6, inside=True)
        extrapolateLsSimple(phi=phiObs_s$ID$, distance=3, inside=False)
    
    mantaMsg('Initializing fluid levelset')
    phiIn_s$ID$.join(phiSIn_s$ID$) # Join static flow map
    extrapolateLsSimple(phi=phiIn_s$ID$, distance=6, inside=True)
    extrapolateLsSimple(phi=phiIn_s$ID$, distance=3, inside=False)
    
    if using_outflow_s$ID$:
        phiOutIn_s$ID$.join(phiOutSIn_s$ID$) # Join static outflow map
        phiOut_s$ID$.join(phiOutIn_s$ID$)
    
    setObstacleFlags(flags=flags_s$ID$, phiObs=phiObs_s$ID$, phiOut=phiOut_s$ID$, phiIn=phiIn_s$ID$, boundaryWidth=1)
    flags_s$ID$.fillGrid()
    
    # reset emission accumulation at the beginning of an adaptive frame
    if not s$ID$.timePerFrame:
        emission_s$ID$.setConst(0.)
    # accumulate emission value per adaptive step for later use in noise computation
    emission_s$ID$.join(emissionIn_s$ID$)
    
    applyEmission(flags=flags_s$ID$, target=density_s$ID$, source=densityIn_s$ID$, emissionTexture=emissionIn_s$ID$, type=FlagInflow|FlagOutflow)
    if using_heat_s$ID$:
        applyEmission(flags=flags_s$ID$, target=heat_s$ID$, source=heatIn_s$ID$, emissionTexture=emissionIn_s$ID$, type=FlagInflow|FlagOutflow)
    
    if using_colors_s$ID$:
        applyEmission(flags=flags_s$ID$, target=color_r_s$ID$, source=color_r_in_s$ID$, emissionTexture=emissionIn_s$ID$, type=FlagInflow|FlagOutflow)
        applyEmission(flags=flags_s$ID$, target=color_g_s$ID$, source=color_g_in_s$ID$, emissionTexture=emissionIn_s$ID$, type=FlagInflow|FlagOutflow)
        applyEmission(flags=flags_s$ID$, target=color_b_s$ID$, source=color_b_in_s$ID$, emissionTexture=emissionIn_s$ID$, type=FlagInflow|FlagOutflow)
    
    if using_fire_s$ID$:
        applyEmission(flags=flags_s$ID$, target=fuel_s$ID$, source=fuelIn_s$ID$, emissionTexture=emissionIn_s$ID$, type=FlagInflow|FlagOutflow)
        applyEmission(flags=flags_s$ID$, target=react_s$ID$, source=reactIn_s$ID$, emissionTexture=emissionIn_s$ID$, type=FlagInflow|FlagOutflow)
    
    mantaMsg('Smoke step / s$ID$.frame: ' + str(s$ID$.frame))
    if using_fire_s$ID$:
        process_burn_$ID$()
    smoke_step_$ID$()
    if using_fire_s$ID$:
        update_flame_$ID$()
    
    s$ID$.step()
    
    fluid_post_step_$ID$()
"#;
pub const SMOKE_STEP: &str = r#"
def smoke_step_$ID$():
    mantaMsg('Smoke step low')
    
    # save original state for later (used during noise creation)
    velTmp_s$ID$.copyFrom(vel_s$ID$)
    
    if using_dissolve_s$ID$:
        mantaMsg('Dissolving smoke')
        dissolveSmoke(flags=flags_s$ID$, density=density_s$ID$, heat=heat_s$ID$, red=color_r_s$ID$, green=color_g_s$ID$, blue=color_b_s$ID$,                       speed=dissolveSpeed_s$ID$, logFalloff=using_logdissolve_s$ID$, dissolveScale=s$ID$.timestep / frameLengthUnscaled_s$ID$)
    
    mantaMsg('Advecting density')
    advectSemiLagrange(flags=flags_s$ID$, vel=vel_s$ID$, grid=density_s$ID$, order=2)
    
    if using_heat_s$ID$:
        mantaMsg('Advecting heat')
        advectSemiLagrange(flags=flags_s$ID$, vel=vel_s$ID$, grid=heat_s$ID$, order=2)
    
    if using_fire_s$ID$:
        mantaMsg('Advecting fire')
        advectSemiLagrange(flags=flags_s$ID$, vel=vel_s$ID$, grid=fuel_s$ID$, order=2)
        advectSemiLagrange(flags=flags_s$ID$, vel=vel_s$ID$, grid=react_s$ID$, order=2)
    
    if using_colors_s$ID$:
        mantaMsg('Advecting colors')
        advectSemiLagrange(flags=flags_s$ID$, vel=vel_s$ID$, grid=color_r_s$ID$, order=2)
        advectSemiLagrange(flags=flags_s$ID$, vel=vel_s$ID$, grid=color_g_s$ID$, order=2)
        advectSemiLagrange(flags=flags_s$ID$, vel=vel_s$ID$, grid=color_b_s$ID$, order=2)
    
    mantaMsg('Advecting velocity')
    advectSemiLagrange(flags=flags_s$ID$, vel=vel_s$ID$, grid=vel_s$ID$, order=2)
    
    if not domainClosed_s$ID$ or using_outflow_s$ID$:
        resetOutflow(flags=flags_s$ID$, real=density_s$ID$)
    
    mantaMsg('Vorticity')
    if using_fire_s$ID$:
        flame_s$ID$.copyFrom(fuel_s$ID$) # temporarily misuse flame grid as vorticity storage
        flame_s$ID$.multConst(flameVorticity_s$ID$ * s$ID$.timestep / frameLengthUnscaled_s$ID$)
    vorticityConfinement(vel=vel_s$ID$, flags=flags_s$ID$, strength=vorticity_s$ID$ * s$ID$.timestep / frameLengthUnscaled_s$ID$, strengthCell=flame_s$ID$ if using_fire_s$ID$ else None)
    
    if using_heat_s$ID$:
        mantaMsg('Adding heat buoyancy')
        addBuoyancy(flags=flags_s$ID$, density=heat_s$ID$, vel=vel_s$ID$, gravity=gravity_s$ID$, coefficient=buoyancy_heat_s$ID$, scale=False)
    mantaMsg('Adding buoyancy')
    addBuoyancy(flags=flags_s$ID$, density=density_s$ID$, vel=vel_s$ID$, gravity=gravity_s$ID$, coefficient=buoyancy_dens_s$ID$, scale=False)
    
    mantaMsg('Adding forces')
    addForceField(flags=flags_s$ID$, vel=vel_s$ID$, force=forces_s$ID$)
    
    # Cells inside obstacle should not contain any density, fire, etc.
    if deleteInObstacle_s$ID$:
        resetInObstacle(flags=flags_s$ID$, density=density_s$ID$, vel=vel_s$ID$, heat=heat_s$ID$, fuel=fuel_s$ID$, flame=flame_s$ID$, red=color_r_s$ID$, green=color_g_s$ID$, blue=color_b_s$ID$)
    
    # add initial velocity
    if using_invel_s$ID$:
        # Using cell centered invels, will be converted to MAC within the function
        setInitialVelocity(flags=flags_s$ID$, vel=vel_s$ID$, invel=invelC_s$ID$)
    
    mantaMsg('Walls')
    setWallBcs(flags=flags_s$ID$, vel=vel_s$ID$, obvel=obvel_s$ID$ if using_obstacle_s$ID$ else None)
    
    preconditioner_s$ID$ = PcMGDynamic if using_obstacle_s$ID$ and obvel_s$ID$.getMax() > 0 else PcMGStatic
    mantaMsg('Using preconditioner: ' + str(preconditioner_s$ID$))
    if using_guiding_s$ID$:
        mantaMsg('Guiding and pressure')
        PD_fluid_guiding(vel=vel_s$ID$, velT=velT_s$ID$, flags=flags_s$ID$, weight=weightGuide_s$ID$, blurRadius=beta_sg$ID$, pressure=pressure_s$ID$, tau=tau_sg$ID$, sigma=sigma_sg$ID$, theta=theta_sg$ID$, preconditioner=preconditioner_s$ID$, zeroPressureFixing=domainClosed_s$ID$)
    else:
        mantaMsg('Pressure')
        solvePressure(flags=flags_s$ID$, vel=vel_s$ID$, pressure=pressure_s$ID$, preconditioner=preconditioner_s$ID$, zeroPressureFixing=domainClosed_s$ID$) # closed domains require pressure fixing

def process_burn_$ID$():
    mantaMsg('Process burn')
    processBurn(fuel=fuel_s$ID$, density=density_s$ID$, react=react_s$ID$, red=color_r_s$ID$, green=color_g_s$ID$, blue=color_b_s$ID$, heat=heat_s$ID$, burningRate=burningRate_s$ID$, flameSmoke=flameSmoke_s$ID$, ignitionTemp=ignitionTemp_s$ID$, maxTemp=maxTemp_s$ID$, flameSmokeColor=flameSmokeColor_s$ID$)

def update_flame_$ID$():
    mantaMsg('Update flame')
    updateFlame(react=react_s$ID$, flame=flame_s$ID$)
"#;
pub const SMOKE_STEP_NOISE: &str = r#"
def smoke_step_noise_$ID$(framenr):
    mantaMsg('Manta step noise, frame ' + str(framenr))
    sn$ID$.frame = framenr
    
    copyRealToVec3(sourceX=texture_u_s$ID$, sourceY=texture_v_s$ID$, sourceZ=texture_w_s$ID$, target=uvGrid0_s$ID$)
    copyRealToVec3(sourceX=texture_u2_s$ID$, sourceY=texture_v2_s$ID$, sourceZ=texture_w2_s$ID$, target=uvGrid1_s$ID$)
    
    flags_sn$ID$.initDomain(boundaryWidth=0, phiWalls=phiObs_sn$ID$, outflow=boundConditions_s$ID$)
    
    mantaMsg('Interpolating grids')
    # Join big obstacle levelset after initDomain() call as it overwrites everything in phiObs
    if using_obstacle_s$ID$:
        phiIn_sn$ID$.copyFrom(phiObsIn_s$ID$) if upres_sn$ID$ <= 1 else interpolateGrid(target=phiIn_sn$ID$, source=phiObsIn_s$ID$) # mis-use phiIn_sn
        phiObs_sn$ID$.join(phiIn_sn$ID$)
    if using_outflow_s$ID$:
        phiOut_sn$ID$.copyFrom(phiOut_s$ID$) if upres_sn$ID$ <= 1 else interpolateGrid(target=phiOut_sn$ID$, source=phiOut_s$ID$)
    phiIn_sn$ID$.copyFrom(phiIn_s$ID$) if upres_sn$ID$ <= 1 else interpolateGrid(target=phiIn_sn$ID$, source=phiIn_s$ID$)
    vel_sn$ID$.copyFrom(velTmp_s$ID$) if upres_sn$ID$ <= 1 else interpolateMACGrid(target=vel_sn$ID$, source=velTmp_s$ID$)
    
    setObstacleFlags(flags=flags_sn$ID$, phiObs=phiObs_sn$ID$, phiOut=phiOut_sn$ID$, phiIn=phiIn_sn$ID$, boundaryWidth=1)
    flags_sn$ID$.fillGrid()
    
    # Interpolate emission grids and apply them to big noise grids
    tmpIn_sn$ID$.copyFrom(densityIn_s$ID$) if upres_sn$ID$ <= 1 else interpolateGrid(source=densityIn_s$ID$, target=tmpIn_sn$ID$)
    emissionIn_sn$ID$.copyFrom(emission_s$ID$) if upres_sn$ID$ <= 1 else interpolateGrid(source=emission_s$ID$, target=emissionIn_sn$ID$)
    
    # Higher-res noise grid needs scaled emission values
    tmpIn_sn$ID$.multConst(float(upres_sn$ID$))
    applyEmission(flags=flags_sn$ID$, target=density_sn$ID$, source=tmpIn_sn$ID$, emissionTexture=emissionIn_sn$ID$, type=FlagInflow|FlagOutflow)
    
    if using_colors_s$ID$:
        tmpIn_sn$ID$.copyFrom(color_r_in_s$ID$) if upres_sn$ID$ <= 1 else interpolateGrid(source=color_r_in_s$ID$, target=tmpIn_sn$ID$)
        applyEmission(flags=flags_sn$ID$, target=color_r_sn$ID$, source=tmpIn_sn$ID$, emissionTexture=emissionIn_sn$ID$, type=FlagInflow|FlagOutflow)
        tmpIn_sn$ID$.copyFrom(color_g_in_s$ID$) if upres_sn$ID$ <= 1 else interpolateGrid(source=color_g_in_s$ID$, target=tmpIn_sn$ID$)
        applyEmission(flags=flags_sn$ID$, target=color_g_sn$ID$, source=tmpIn_sn$ID$, emissionTexture=emissionIn_sn$ID$, type=FlagInflow|FlagOutflow)
        tmpIn_sn$ID$.copyFrom(color_b_in_s$ID$) if upres_sn$ID$ <= 1 else interpolateGrid(source=color_b_in_s$ID$, target=tmpIn_sn$ID$)
        applyEmission(flags=flags_sn$ID$, target=color_b_sn$ID$, source=tmpIn_sn$ID$, emissionTexture=emissionIn_sn$ID$, type=FlagInflow|FlagOutflow)
    
    if using_fire_s$ID$:
        tmpIn_sn$ID$.copyFrom(fuelIn_s$ID$) if upres_sn$ID$ <= 1 else interpolateGrid(source=fuelIn_s$ID$, target=tmpIn_sn$ID$)
        applyEmission(flags=flags_sn$ID$, target=fuel_sn$ID$, source=tmpIn_sn$ID$, emissionTexture=emissionIn_sn$ID$, type=FlagInflow|FlagOutflow)
        tmpIn_sn$ID$.copyFrom(reactIn_s$ID$) if upres_sn$ID$ <= 1 else interpolateGrid(source=reactIn_s$ID$, target=tmpIn_sn$ID$)
        applyEmission(flags=flags_sn$ID$, target=react_sn$ID$, source=tmpIn_sn$ID$, emissionTexture=emissionIn_sn$ID$, type=FlagInflow|FlagOutflow)
    
    mantaMsg('Noise step / sn$ID$.frame: ' + str(sn$ID$.frame))
    if using_fire_s$ID$:
        process_burn_noise_$ID$()
    step_noise_$ID$()
    if using_fire_s$ID$:
        update_flame_noise_$ID$()
    
    sn$ID$.step()
    
    copyVec3ToReal(source=uvGrid0_s$ID$, targetX=texture_u_s$ID$, targetY=texture_v_s$ID$, targetZ=texture_w_s$ID$)
    copyVec3ToReal(source=uvGrid1_s$ID$, targetX=texture_u2_s$ID$, targetY=texture_v2_s$ID$, targetZ=texture_w2_s$ID$)

def step_noise_$ID$():
    mantaMsg('Smoke step noise')
    
    if using_dissolve_s$ID$:
        mantaMsg('Dissolving noise')
        dissolveSmoke(flags=flags_sn$ID$, density=density_sn$ID$, heat=None, red=color_r_sn$ID$, green=color_g_sn$ID$, blue=color_b_sn$ID$,                       speed=dissolveSpeed_s$ID$, logFalloff=using_logdissolve_s$ID$, dissolveScale=s$ID$.timestep / frameLengthUnscaled_s$ID$)
    
    mantaMsg('Advecting UVs and updating UV weight')
    advectSemiLagrange(flags=flags_s$ID$, vel=vel_s$ID$, grid=uvGrid0_s$ID$, order=2)
    updateUvWeight(resetTime=sn$ID$.timestep*10.0 , index=0, numUvs=uvs_s$ID$, uv=uvGrid0_s$ID$, offset=uvs_offset_s$ID$)
    advectSemiLagrange(flags=flags_s$ID$, vel=vel_s$ID$, grid=uvGrid1_s$ID$, order=2)
    updateUvWeight(resetTime=sn$ID$.timestep*10.0 , index=1, numUvs=uvs_s$ID$, uv=uvGrid1_s$ID$, offset=uvs_offset_s$ID$)
    
    if not domainClosed_s$ID$ or using_outflow_s$ID$:
        resetOutflow(flags=flags_sn$ID$, real=density_sn$ID$)
    
    mantaMsg('Energy')
    computeEnergy(flags=flags_s$ID$, vel=vel_s$ID$, energy=energy_s$ID$)
    
    tmpFlags_s$ID$.copyFrom(flags_s$ID$)
    extrapolateSimpleFlags(flags=flags_s$ID$, val=tmpFlags_s$ID$, distance=2, flagFrom=FlagObstacle, flagTo=FlagFluid)
    extrapolateSimpleFlags(flags=tmpFlags_s$ID$, val=energy_s$ID$, distance=6, flagFrom=FlagFluid, flagTo=FlagObstacle)
    computeWaveletCoeffs(energy_s$ID$)
    
    sStr_s$ID$ = 1.0 * wltStrength_s$ID$
    sPos_s$ID$ = 2.0
    
    mantaMsg('Applying noise vec')
    for o in range(octaves_s$ID$):
        uvWeight_s$ID$ = getUvWeight(uvGrid0_s$ID$)
        applyNoiseVec3(flags=flags_sn$ID$, target=vel_sn$ID$, noise=wltnoise_sn$ID$, scale=sStr_s$ID$ * uvWeight_s$ID$, scaleSpatial=sPos_s$ID$ , weight=energy_s$ID$, uv=uvGrid0_s$ID$)
        uvWeight_s$ID$ = getUvWeight(uvGrid1_s$ID$)
        applyNoiseVec3(flags=flags_sn$ID$, target=vel_sn$ID$, noise=wltnoise_sn$ID$, scale=sStr_s$ID$ * uvWeight_s$ID$, scaleSpatial=sPos_s$ID$ , weight=energy_s$ID$, uv=uvGrid1_s$ID$)
        
        sStr_s$ID$ *= 0.06 # magic kolmogorov factor 
        sPos_s$ID$ *= 2.0 
    
    for substep in range(int(upres_sn$ID$)):
        if using_colors_s$ID$: 
            mantaMsg('Advecting colors noise')
            advectSemiLagrange(flags=flags_sn$ID$, vel=vel_sn$ID$, grid=color_r_sn$ID$, order=2)
            advectSemiLagrange(flags=flags_sn$ID$, vel=vel_sn$ID$, grid=color_g_sn$ID$, order=2)
            advectSemiLagrange(flags=flags_sn$ID$, vel=vel_sn$ID$, grid=color_b_sn$ID$, order=2)
        
        if using_fire_s$ID$: 
            mantaMsg('Advecting fire noise')
            advectSemiLagrange(flags=flags_sn$ID$, vel=vel_sn$ID$, grid=fuel_sn$ID$, order=2)
            advectSemiLagrange(flags=flags_sn$ID$, vel=vel_sn$ID$, grid=react_sn$ID$, order=2)
        
        mantaMsg('Advecting density noise')
        advectSemiLagrange(flags=flags_sn$ID$, vel=vel_sn$ID$, grid=density_sn$ID$, order=2)

def process_burn_noise_$ID$():
    mantaMsg('Process burn noise')
    processBurn(fuel=fuel_sn$ID$, density=density_sn$ID$, react=react_sn$ID$, red=color_r_sn$ID$, green=color_g_sn$ID$, blue=color_b_sn$ID$, burningRate=burningRate_s$ID$, flameSmoke=flameSmoke_s$ID$, ignitionTemp=ignitionTemp_s$ID$, maxTemp=maxTemp_s$ID$, flameSmokeColor=flameSmokeColor_s$ID$)

def update_flame_noise_$ID$():
    mantaMsg('Update flame noise')
    updateFlame(react=react_sn$ID$, flame=flame_sn$ID$)
"#;
pub const SMOKE_LOAD_DATA: &str = r#"
def smoke_load_data_$ID$(path, framenr, file_format, resumable):
    mantaMsg('Smoke load data')
    dict = { **fluid_data_dict_final_s$ID$, **fluid_data_dict_resume_s$ID$, **smoke_data_dict_final_s$ID$, **smoke_data_dict_resume_s$ID$ } if resumable else { **fluid_data_dict_final_s$ID$, **smoke_data_dict_final_s$ID$ }
    fluid_file_import_s$ID$(dict=dict, path=path, framenr=framenr, file_format=file_format, file_name=file_data_s$ID$)
    
    copyVec3ToReal(source=vel_s$ID$, targetX=x_vel_s$ID$, targetY=y_vel_s$ID$, targetZ=z_vel_s$ID$)
"#;
pub const SMOKE_LOAD_NOISE: &str = r#"
def smoke_load_noise_$ID$(path, framenr, file_format, resumable):
    mantaMsg('Smoke load noise')
    dict = { **smoke_noise_dict_final_s$ID$, **smoke_noise_dict_resume_s$ID$ } if resumable else { **smoke_noise_dict_final_s$ID$ } 
    fluid_file_import_s$ID$(dict=dict, path=path, framenr=framenr, file_format=file_format, file_name=file_noise_s$ID$)
    
    if resumable:
        # Fill up xyz texture grids, important when resuming a bake
        copyVec3ToReal(source=uvGrid0_s$ID$, targetX=texture_u_s$ID$, targetY=texture_v_s$ID$, targetZ=texture_w_s$ID$)
        copyVec3ToReal(source=uvGrid1_s$ID$, targetX=texture_u2_s$ID$, targetY=texture_v2_s$ID$, targetZ=texture_w2_s$ID$)
"#;
pub const SMOKE_SAVE_DATA: &str = r#"
def smoke_save_data_$ID$(path, framenr, file_format, resumable):
    mantaMsg('Smoke save data')
    start_time = time.time()
    dict = { **fluid_data_dict_final_s$ID$, **fluid_data_dict_resume_s$ID$, **smoke_data_dict_final_s$ID$, **smoke_data_dict_resume_s$ID$ } if resumable else { **fluid_data_dict_final_s$ID$, **smoke_data_dict_final_s$ID$ } 
    if not withMPSave or isWindows:
        fluid_file_export_s$ID$(dict=dict, path=path, framenr=framenr, file_format=file_format, file_name=file_data_s$ID$, clipGrid=density_s$ID$)
    else:
        fluid_cache_multiprocessing_start_$ID$(function=fluid_file_export_s$ID$, file_name=file_data_s$ID$, framenr=framenr, format_data=file_format, path_data=path, dict=dict, do_join=False)
    mantaMsg('--- Save: %s seconds ---' % (time.time() - start_time))
"#;
pub const SMOKE_SAVE_NOISE: &str = r#"
def smoke_save_noise_$ID$(path, framenr, file_format, resumable):
    mantaMsg('Smoke save noise')
    dict = { **smoke_noise_dict_final_s$ID$, **smoke_noise_dict_resume_s$ID$ } if resumable else { **smoke_noise_dict_final_s$ID$ } 
    if not withMPSave or isWindows:
        fluid_file_export_s$ID$(dict=dict, framenr=framenr, file_format=file_format, path=path, file_name=file_noise_s$ID$, clipGrid=density_sn$ID$)
    else:
        fluid_cache_multiprocessing_start_$ID$(function=fluid_file_export_s$ID$, file_name=file_noise_s$ID$, framenr=framenr, format_data=file_format, path_data=path, dict=dict, do_join=False)
"#;
pub const SMOKE_STANDALONE: &str = r#"
# Helper function to call cache load functions
def load_data(frame, cache_resumable):
    smoke_load_data_$ID$(os.path.join(cache_dir, 'data'), frame, file_format_data, cache_resumable)
    if using_noise_s$ID$:
        smoke_load_noise_$ID$(os.path.join(cache_dir, 'noise'), frame, file_format_data, cache_resumable)
    if using_guiding_s$ID$:
        fluid_load_guiding_$ID$(os.path.join(cache_dir, 'guiding'), frame, file_format_data)

# Helper function to call step functions
def step(frame):
    smoke_adaptive_step_$ID$(frame)
    if using_noise_s$ID$:
        smoke_step_noise_$ID$(frame)
"#;
pub const FRAGMENTS: &[(&str,&str)] = &[("smoke_variables",SMOKE_VARIABLES), ("smoke_variables_noise",SMOKE_VARIABLES_NOISE), ("smoke_wavelet_noise",SMOKE_WAVELET_NOISE), ("smoke_with_heat",SMOKE_WITH_HEAT), ("smoke_with_colors",SMOKE_WITH_COLORS), ("smoke_with_fire",SMOKE_WITH_FIRE), ("smoke_alloc",SMOKE_ALLOC), ("smoke_alloc_noise",SMOKE_ALLOC_NOISE), ("smoke_alloc_colors",SMOKE_ALLOC_COLORS), ("smoke_alloc_colors_noise",SMOKE_ALLOC_COLORS_NOISE), ("smoke_init_colors",SMOKE_INIT_COLORS), ("smoke_init_colors_noise",SMOKE_INIT_COLORS_NOISE), ("smoke_alloc_heat",SMOKE_ALLOC_HEAT), ("smoke_alloc_fire",SMOKE_ALLOC_FIRE), ("smoke_alloc_fire_noise",SMOKE_ALLOC_FIRE_NOISE), ("smoke_adaptive_step",SMOKE_ADAPTIVE_STEP), ("smoke_step",SMOKE_STEP), ("smoke_step_noise",SMOKE_STEP_NOISE), ("smoke_load_data",SMOKE_LOAD_DATA), ("smoke_load_noise",SMOKE_LOAD_NOISE), ("smoke_save_data",SMOKE_SAVE_DATA), ("smoke_save_noise",SMOKE_SAVE_NOISE), ("smoke_standalone",SMOKE_STANDALONE)];

pub fn fragment(name:&str)->Option<&'static str>{FRAGMENTS.iter().find(|(n,_)|*n==name).map(|(_,s)|*s)}
/// Placeholder names `$NAME$` in order of first appearance.
pub fn placeholders(template:&str)->Vec<String>{let mut out:Vec<String>=Vec::new();let b=template.as_bytes();let mut i=0;while i<b.len(){if b[i]==b'$'{if let Some(j)=template[i+1..].find('$'){let n=&template[i+1..i+1+j];if !n.is_empty()&&n.chars().all(|c|c.is_ascii_uppercase()||c.is_ascii_digit()||c=='_')&&!out.iter().any(|x|x==n){out.push(n.to_string());}i+=j+2;continue;}}i+=1;}out}
/// Substitute `$NAME$` from map; unknown names become empty (RNA-map behaviour).
pub fn substitute(template:&str,map:&HashMap<String,String>)->String{let mut out=String::new();for line in template.lines(){let mut rest=line;while let Some(a)=rest.find('$'){out.push_str(&rest[..a]);let tail=&rest[a+1..];match tail.find('$'){Some(b)=>{let n=&tail[..b];out.push_str(map.get(n).map(|s|s.as_str()).unwrap_or(""));rest=&tail[b+1..];}None=>{out.push('$');rest=tail;}}}out.push_str(rest);out.push('\n');}out}
pub fn assemble(names:&[&str],map:&HashMap<String,String>)->String{let mut s=String::new();for n in names{if let Some(f)=fragment(n){s.push_str(&substitute(f,map));}}s}
#[cfg(test)] mod tests{use super::*;#[test]fn t(){assert!(!FRAGMENTS.is_empty());let mut m=HashMap::new();m.insert("ID".to_string(),"7".to_string());assert!(assemble(&[FRAGMENTS[0].0],&m).len()>0);assert!(placeholders("$ID$ x $RESX$ $ID$")==vec!["ID".to_string(),"RESX".to_string()]);}}
