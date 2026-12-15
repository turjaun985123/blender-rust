//! Shared fluid Python script fragments (solvers, variables, alloc, bake, IO, standalone headers).
//! Write-only conversion; not built or tested (standing order).
pub const ORIGINAL_PATH: &str = "intern/mantaflow/intern/strings/fluid_script.h";
pub const ORIGINAL_LINES: u32 = 828;
pub const STATUS: &str = "written";
use std::collections::HashMap;
pub const MANTA_IMPORT: &str = r#"from manta import *
from math import inf
import os.path, shutil, math, sys, gc, multiprocessing, platform, time

withMPBake = False # Bake files asynchronously
withMPSave = False # Save files asynchronously
isWindows = platform.system() != 'Darwin' and platform.system() != 'Linux'
# TODO(sebbas): Use this to simulate Windows multiprocessing (has default mode spawn)
#try:
#    multiprocessing.set_start_method('spawn')
#except:
#    pass
"#;
pub const MANTA_DEBUGLEVEL: &str = r#"
def set_manta_debuglevel(level):
    setDebugLevel(level=level)
 # level 0 = mute all output from manta
"#;
pub const FLUID_SOLVER: &str = r#"
mantaMsg('Solver base')
s$ID$ = Solver(name='solver_base$ID$', gridSize=gs_s$ID$, dim=dim_s$ID$)
"#;
pub const FLUID_SOLVER_NOISE: &str = r#"
mantaMsg('Solver noise')
sn$ID$ = Solver(name='solver_noise$ID$', gridSize=gs_sn$ID$)
"#;
pub const FLUID_SOLVER_MESH: &str = r#"
mantaMsg('Solver mesh')
sm$ID$ = Solver(name='solver_mesh$ID$', gridSize=gs_sm$ID$)
"#;
pub const FLUID_SOLVER_PARTICLES: &str = r#"
mantaMsg('Solver particles')
sp$ID$ = Solver(name='solver_particles$ID$', gridSize=gs_sp$ID$)
"#;
pub const FLUID_SOLVER_GUIDING: &str = r#"
mantaMsg('Solver guiding')
sg$ID$ = Solver(name='solver_guiding$ID$', gridSize=gs_sg$ID$)
"#;
pub const FLUID_SOLVER_VISCOSITY: &str = r#"
mantaMsg('Solver viscosity')
sv$ID$ = Solver(name='solver_viscosity$ID$', gridSize=gs_sv$ID$, dim=dim_s$ID$)
"#;
pub const FLUID_VARIABLES: &str = r#"
mantaMsg('Fluid variables')
dim_s$ID$     = $SOLVER_DIM$
res_s$ID$     = $RES$
gravity_s$ID$ = vec3($GRAVITY_X$, $GRAVITY_Y$, $GRAVITY_Z$) # in SI unit (e.g. m/s^2)
gs_s$ID$      = vec3($RESX$, $RESY$, $RESZ$)
maxVel_s$ID$  = 0

domainClosed_s$ID$     = $DOMAIN_CLOSED$
boundConditions_s$ID$  = '$BOUND_CONDITIONS$'
boundaryWidth_s$ID$    = $BOUNDARY_WIDTH$
deleteInObstacle_s$ID$ = $DELETE_IN_OBSTACLE$

using_smoke_s$ID$        = $USING_SMOKE$
using_liquid_s$ID$       = $USING_LIQUID$
using_noise_s$ID$        = $USING_NOISE$
using_adaptTime_s$ID$    = $USING_ADAPTIVETIME$
using_obstacle_s$ID$     = $USING_OBSTACLE$
using_guiding_s$ID$      = $USING_GUIDING$
using_fractions_s$ID$    = $USING_FRACTIONS$
using_invel_s$ID$        = $USING_INVEL$
using_outflow_s$ID$      = $USING_OUTFLOW$
using_sndparts_s$ID$     = $USING_SNDPARTS$
using_speedvectors_s$ID$ = $USING_SPEEDVECTORS$
using_diffusion_s$ID$    = $USING_DIFFUSION$

# Fluid time params
timeScale_s$ID$    = $TIME_SCALE$
timeTotal_s$ID$    = $TIME_TOTAL$
timePerFrame_s$ID$ = $TIME_PER_FRAME$

# In Blender fluid.c: frame_length = DT_DEFAULT * (25.0 / fps) * time_scale
# with DT_DEFAULT = 0.1
frameLength_s$ID$ = $FRAME_LENGTH$
frameLengthUnscaled_s$ID$ = frameLength_s$ID$ / timeScale_s$ID$
frameLengthRaw_s$ID$ = 0.1 * 25 # dt = 0.1 at 25 fps

dt0_s$ID$          = $DT$
cflCond_s$ID$      = $CFL$
timestepsMin_s$ID$ = $TIMESTEPS_MIN$
timestepsMax_s$ID$ = $TIMESTEPS_MAX$

# Start and stop for simulation
current_frame_s$ID$ = $CURRENT_FRAME$
start_frame_s$ID$   = $START_FRAME$
end_frame_s$ID$     = $END_FRAME$

# Fluid diffusion / viscosity
domainSize_s$ID$ = $FLUID_DOMAIN_SIZE$ # longest domain side in meters
kinViscosity_s$ID$ = $FLUID_VISCOSITY$ / (domainSize_s$ID$*domainSize_s$ID$) # kinematic viscosity in m^2/s

# Factors to convert Blender units to Manta units
ratioMetersToRes_s$ID$ = float(domainSize_s$ID$) / float(res_s$ID$) # [meters / cells]
mantaMsg('1 Mantaflow cell is ' + str(ratioMetersToRes_s$ID$) + ' Blender length units long.')

ratioResToBLength_s$ID$ = float(res_s$ID$) / float(domainSize_s$ID$) # [cells / blength] (blength: cm, m, or km, ... )
mantaMsg('1 Blender length unit is ' + str(ratioResToBLength_s$ID$) + ' Mantaflow cells long.')

ratioBTimeToTimestep_s$ID$ = float(1) / float(frameLengthRaw_s$ID$) # the time within 1 blender time unit, see also fluid.c
mantaMsg('1 Blender time unit is ' + str(ratioBTimeToTimestep_s$ID$) + ' Mantaflow time units long.')

ratioFrameToFramelength_s$ID$ = float(1) / float(frameLengthUnscaled_s$ID$ ) # the time within 1 frame
mantaMsg('frame / frameLength is ' + str(ratioFrameToFramelength_s$ID$) + ' Mantaflow time units long.')

scaleAcceleration_s$ID$ = ratioResToBLength_s$ID$ * (ratioBTimeToTimestep_s$ID$**2)# [meters/btime^2] to [cells/timestep^2] (btime: sec, min, or h, ...)
mantaMsg('scaleAcceleration is ' + str(scaleAcceleration_s$ID$))

scaleSpeedFrames_s$ID$ = ratioResToBLength_s$ID$ * ratioFrameToFramelength_s$ID$ # [blength/frame] to [cells/frameLength]
mantaMsg('scaleSpeed is ' + str(scaleSpeedFrames_s$ID$))

gravity_s$ID$ *= scaleAcceleration_s$ID$ # scale from world acceleration to cell based acceleration

# OpenVDB options
vdbCompression_s$ID$ = $COMPRESSION_OPENVDB$
vdbPrecision_s$ID$ = $PRECISION_OPENVDB$
vdbClip_s$ID$ = $CLIP_OPENVDB$

# Cache file names
file_data_s$ID$ = '$NAME_DATA$'
file_noise_s$ID$ = '$NAME_NOISE$'
file_mesh_s$ID$ = '$NAME_MESH$'
file_meshvel_s$ID$ = '$NAME_MESH$'
file_particles_s$ID$ = '$NAME_PARTICLES$'
file_guiding_s$ID$ = '$NAME_GUIDING$'"#;
pub const FLUID_VARIABLES_NOISE: &str = r#"
mantaMsg('Fluid variables noise')
upres_sn$ID$  = $NOISE_SCALE$
gs_sn$ID$     = vec3(upres_sn$ID$*gs_s$ID$.x, upres_sn$ID$*gs_s$ID$.y, upres_sn$ID$*gs_s$ID$.z)
"#;
pub const FLUID_VARIABLES_MESH: &str = r#"
mantaMsg('Fluid variables mesh')
upres_sm$ID$  = $MESH_SCALE$
gs_sm$ID$     = vec3(upres_sm$ID$*gs_s$ID$.x, upres_sm$ID$*gs_s$ID$.y, upres_sm$ID$*gs_s$ID$.z)
"#;
pub const FLUID_VARIABLES_PARTICLES: &str = r#"
mantaMsg('Fluid variables particles')
upres_sp$ID$  = $PARTICLE_SCALE$
gs_sp$ID$     = vec3(upres_sp$ID$*gs_s$ID$.x, upres_sp$ID$*gs_s$ID$.y, upres_sp$ID$*gs_s$ID$.z)
"#;
pub const FLUID_VARIABLES_GUIDING: &str = r#"
mantaMsg('Fluid variables guiding')
gs_sg$ID$   = vec3($GUIDING_RESX$, $GUIDING_RESY$, $GUIDING_RESZ$)

alpha_sg$ID$ = $GUIDING_ALPHA$
beta_sg$ID$  = $GUIDING_BETA$
gamma_sg$ID$ = $GUIDING_FACTOR$
tau_sg$ID$   = 1.0
sigma_sg$ID$ = 0.99/tau_sg$ID$
theta_sg$ID$ = 1.0
"#;
pub const FLUID_VARIABLES_VISCOSITY: &str = r#"
gs_sv$ID$    = vec3($RESX$*2, $RESY$*2, $RESZ$*2)
"#;
pub const FLUID_WITH_OBSTACLE: &str = r#"
using_obstacle_s$ID$ = True
"#;
pub const FLUID_WITH_GUIDING: &str = r#"
using_guiding_s$ID$ = True
"#;
pub const FLUID_WITH_FRACTIONS: &str = r#"
using_fractions_s$ID$ = True
"#;
pub const FLUID_WITH_INVEL: &str = r#"
using_invel_s$ID$ = True
"#;
pub const FLUID_WITH_OUTFLOW: &str = r#"
using_outflow_s$ID$ = True
"#;
pub const FLUID_WITH_SNDPARTS: &str = r#"
using_sndparts_s$ID$ = True
"#;
pub const FLUID_TIME_STEPPING: &str = r#"
mantaMsg('Fluid adaptive time stepping')
s$ID$.frameLength  = frameLength_s$ID$
s$ID$.timestepMin  = s$ID$.frameLength / max(1, timestepsMax_s$ID$)
s$ID$.timestepMax  = s$ID$.frameLength / max(1, timestepsMin_s$ID$)
s$ID$.cfl          = cflCond_s$ID$
s$ID$.timePerFrame = timePerFrame_s$ID$
s$ID$.timestep     = dt0_s$ID$
s$ID$.timeTotal    = timeTotal_s$ID$
#mantaMsg('timestep: ' + str(s$ID$.timestep) + ' // timPerFrame: ' + str(s$ID$.timePerFrame) + ' // frameLength: ' + str(s$ID$.frameLength) + ' // timeTotal: ' + str(s$ID$.timeTotal) )
"#;
pub const FLUID_ADAPT_TIME_STEP: &str = r#"
def fluid_adapt_time_step_$ID$():
    mantaMsg('Fluid adapt time step')
    
    # time params are animatable
    s$ID$.frameLength = frameLength_s$ID$
    s$ID$.cfl         = cflCond_s$ID$
    s$ID$.timestepMin  = s$ID$.frameLength / max(1, timestepsMax_s$ID$)
    s$ID$.timestepMax  = s$ID$.frameLength / max(1, timestepsMin_s$ID$)
    
    # ensure that vel grid is full (remember: adaptive domain can reallocate solver)
    copyRealToVec3(sourceX=x_vel_s$ID$, sourceY=y_vel_s$ID$, sourceZ=z_vel_s$ID$, target=vel_s$ID$)
    maxVel_s$ID$ = vel_s$ID$.getMax() if vel_s$ID$ else 0
    if using_adaptTime_s$ID$:
        mantaMsg('Adapt timestep, maxvel: ' + str(maxVel_s$ID$))
        s$ID$.adaptTimestep(maxVel_s$ID$)
"#;
pub const FLUID_ALLOC: &str = r#"
mantaMsg('Fluid alloc data')
flags_s$ID$       = s$ID$.create(FlagGrid, name='$NAME_FLAGS$')
vel_s$ID$         = s$ID$.create(MACGrid, name='$NAME_VELOCITY$', sparse=True)
velTmp_s$ID$      = s$ID$.create(MACGrid, name='$NAME_VELOCITYTMP$', sparse=True)
x_vel_s$ID$       = s$ID$.create(RealGrid, name='$NAME_VELOCITY_X$')
y_vel_s$ID$       = s$ID$.create(RealGrid, name='$NAME_VELOCITY_Y$')
z_vel_s$ID$       = s$ID$.create(RealGrid, name='$NAME_VELOCITY_Z$')
pressure_s$ID$    = s$ID$.create(RealGrid, name='$NAME_PRESSURE$')
phiObs_s$ID$      = s$ID$.create(LevelsetGrid, name='$NAME_PHIOBS$')
phiSIn_s$ID$      = s$ID$.create(LevelsetGrid, name='$NAME_PHISIN$') # helper for static flow objects
phiIn_s$ID$       = s$ID$.create(LevelsetGrid, name='$NAME_PHIIN$')
phiOut_s$ID$      = s$ID$.create(LevelsetGrid, name='$NAME_PHIOUT$')
forces_s$ID$      = s$ID$.create(Vec3Grid, name='$NAME_FORCES$')
x_force_s$ID$     = s$ID$.create(RealGrid, name='$NAME_FORCES_X$')
y_force_s$ID$     = s$ID$.create(RealGrid, name='$NAME_FORCES_Y$')
z_force_s$ID$     = s$ID$.create(RealGrid, name='$NAME_FORCES_Z$')
obvel_s$ID$       = None

# Set some initial values
phiObs_s$ID$.setConst(9999)
phiSIn_s$ID$.setConst(9999)
phiIn_s$ID$.setConst(9999)
phiOut_s$ID$.setConst(9999)

# Keep track of important objects in dict to load them later on
fluid_data_dict_final_s$ID$  = { 'vel' : vel_s$ID$ }
fluid_data_dict_resume_s$ID$ = { 'phiObs' : phiObs_s$ID$, 'phiIn' : phiIn_s$ID$, 'phiOut' : phiOut_s$ID$, 'flags' : flags_s$ID$, 'velTmp' : velTmp_s$ID$ }
"#;
pub const FLUID_ALLOC_OBSTACLE: &str = r#"
mantaMsg('Allocating obstacle data')
numObs_s$ID$     = s$ID$.create(RealGrid, name='$NAME_NUMOBS$')
phiObsSIn_s$ID$  = s$ID$.create(LevelsetGrid, name='$NAME_PHIOBSSIN$') # helper for static obstacle objects
phiObsIn_s$ID$   = s$ID$.create(LevelsetGrid, name='$NAME_PHIOBSIN$')
obvel_s$ID$      = s$ID$.create(MACGrid, name='$NAME_OBVEL$')
obvelC_s$ID$     = s$ID$.create(Vec3Grid, name='$NAME_OBVELC$')
x_obvel_s$ID$    = s$ID$.create(RealGrid, name='$NAME_OBVEL_X$')
y_obvel_s$ID$    = s$ID$.create(RealGrid, name='$NAME_OBVEL_Y$')
z_obvel_s$ID$    = s$ID$.create(RealGrid, name='$NAME_OBVEL_Z$')

# Set some initial values
phiObsSIn_s$ID$.setConst(9999)
phiObsIn_s$ID$.setConst(9999)

if 'fluid_data_dict_resume_s$ID$' in globals():
    fluid_data_dict_resume_s$ID$.update(phiObsIn=phiObsIn_s$ID$)
"#;
pub const FLUID_ALLOC_GUIDING: &str = r#"
mantaMsg('Allocating guiding data')
velT_s$ID$        = s$ID$.create(MACGrid, name='$NAME_VELT$')
weightGuide_s$ID$ = s$ID$.create(RealGrid, name='$NAME_WEIGHTGUIDE$')
numGuides_s$ID$   = s$ID$.create(RealGrid, name='$NAME_NUMGUIDES$')
phiGuideIn_s$ID$  = s$ID$.create(LevelsetGrid, name='$NAME_PHIGUIDEIN$')
guidevelC_s$ID$   = s$ID$.create(Vec3Grid, name='$NAME_GUIDEVELC$')
x_guidevel_s$ID$  = s$ID$.create(RealGrid, name='$NAME_GUIDEVEL_X$')
y_guidevel_s$ID$  = s$ID$.create(RealGrid, name='$NAME_GUIDEVEL_Y$')
z_guidevel_s$ID$  = s$ID$.create(RealGrid, name='$NAME_GUIDEVEL_Z$')

# Final guide vel grid needs to have independent size
guidevel_sg$ID$   = sg$ID$.create(MACGrid, name='$NAME_VELOCITY_GUIDE$')

# Keep track of important objects in dict to load them later on
fluid_guiding_dict_s$ID$ = { 'guidevel' : guidevel_sg$ID$ }
"#;
pub const FLUID_ALLOC_FRACTIONS: &str = r#"
mantaMsg('Allocating fractions data')
fractions_s$ID$ = s$ID$.create(MACGrid, name='$NAME_FRACTIONS$')
"#;
pub const FLUID_ALLOC_INVEL: &str = r#"
mantaMsg('Allocating initial velocity data')
invelC_s$ID$  = s$ID$.create(VecGrid, name='$NAME_INVELC$')
x_invel_s$ID$ = s$ID$.create(RealGrid, name='$NAME_INVEL_X$')
y_invel_s$ID$ = s$ID$.create(RealGrid, name='$NAME_INVEL_Y$')
z_invel_s$ID$ = s$ID$.create(RealGrid, name='$NAME_INVEL_Z$')
"#;
pub const FLUID_ALLOC_OUTFLOW: &str = r#"
mantaMsg('Allocating outflow data')
phiOutSIn_s$ID$ = s$ID$.create(LevelsetGrid, name='$NAME_PHIOUTSIN$') # helper for static outflow objects
phiOutIn_s$ID$  = s$ID$.create(LevelsetGrid, name='$NAME_PHIOUTIN$')

# Set some initial values
phiOutSIn_s$ID$.setConst(9999)
phiOutIn_s$ID$.setConst(9999)

if 'fluid_data_dict_resume_s$ID$' in globals():
    fluid_data_dict_resume_s$ID$.update(phiOutIn=phiOutIn_s$ID$)
"#;
pub const FLUID_PRE_STEP: &str = r#"
def fluid_pre_step_$ID$():
    mantaMsg('Fluid pre step')
    
    phiObs_s$ID$.setConst(9999)
    phiOut_s$ID$.setConst(9999)
    
    # Main vel grid is copied in adapt time step function
    
    if using_obstacle_s$ID$:
        # Average out velocities from multiple obstacle objects at one cell
        x_obvel_s$ID$.safeDivide(numObs_s$ID$)
        y_obvel_s$ID$.safeDivide(numObs_s$ID$)
        z_obvel_s$ID$.safeDivide(numObs_s$ID$)
        copyRealToVec3(sourceX=x_obvel_s$ID$, sourceY=y_obvel_s$ID$, sourceZ=z_obvel_s$ID$, target=obvelC_s$ID$)
    
    if using_invel_s$ID$:
        copyRealToVec3(sourceX=x_invel_s$ID$, sourceY=y_invel_s$ID$, sourceZ=z_invel_s$ID$, target=invelC_s$ID$)
    
    if using_guiding_s$ID$:
        weightGuide_s$ID$.multConst(0)
        weightGuide_s$ID$.addConst(alpha_sg$ID$)
        interpolateMACGrid(source=guidevel_sg$ID$, target=velT_s$ID$)
        velT_s$ID$.multConst(vec3(gamma_sg$ID$))
    
    x_force_s$ID$.multConst(scaleSpeedFrames_s$ID$)
    y_force_s$ID$.multConst(scaleSpeedFrames_s$ID$)
    z_force_s$ID$.multConst(scaleSpeedFrames_s$ID$)
    copyRealToVec3(sourceX=x_force_s$ID$, sourceY=y_force_s$ID$, sourceZ=z_force_s$ID$, target=forces_s$ID$)
    
    # If obstacle has velocity, i.e. is a moving obstacle, switch to dynamic preconditioner
    if using_smoke_s$ID$ and using_obstacle_s$ID$ and obvelC_s$ID$.getMax() > 0:
        mantaMsg('Using dynamic preconditioner')
        preconditioner_s$ID$ = PcMGDynamic
    else:
        mantaMsg('Using static preconditioner')
        preconditioner_s$ID$ = PcMGStatic
"#;
pub const FLUID_POST_STEP: &str = r#"
def fluid_post_step_$ID$():
    mantaMsg('Fluid post step')
    
    # Copy vel grid to reals grids (which Blender internal will in turn use for vel access)
    copyVec3ToReal(source=vel_s$ID$, targetX=x_vel_s$ID$, targetY=y_vel_s$ID$, targetZ=z_vel_s$ID$)
    if using_guiding_s$ID$:
        copyVec3ToReal(source=guidevel_sg$ID$, targetX=x_guidevel_s$ID$, targetY=y_guidevel_s$ID$, targetZ=z_guidevel_s$ID$)
"#;
pub const FLUID_DELETE_ALL: &str = r#"
mantaMsg('Deleting fluid')
# Clear all helper dictionaries first
mantaMsg('Clear helper dictionaries')
if 'liquid_data_dict_final_s$ID$' in globals(): liquid_data_dict_final_s$ID$.clear()
if 'liquid_data_dict_resume_s$ID$' in globals(): liquid_data_dict_resume_s$ID$.clear()
if 'liquid_mesh_dict_s$ID$' in globals(): liquid_mesh_dict_s$ID$.clear()
if 'liquid_meshvel_dict_s$ID$' in globals(): liquid_meshvel_dict_s$ID$.clear()
if 'liquid_particles_final_dict_s$ID$' in globals(): liquid_particles_final_dict_s$ID$.clear()
if 'liquid_particles_resume_dict_s$ID$' in globals(): liquid_particles_resume_dict_s$ID$.clear()

if 'smoke_data_dict_final_s$ID$' in globals(): smoke_data_dict_final_s$ID$.clear()
if 'smoke_data_dict_resume_s$ID$' in globals(): smoke_data_dict_resume_s$ID$.clear()
if 'smoke_noise_dict_final_s$ID$' in globals(): smoke_noise_dict_final_s$ID$.clear()
if 'smoke_noise_dict_resume_s$ID$' in globals(): smoke_noise_dict_resume_s$ID$.clear()

if 'fluid_data_dict_final_s$ID$' in globals(): fluid_data_dict_final_s$ID$.clear()
if 'fluid_data_dict_resume_s$ID$' in globals(): fluid_data_dict_resume_s$ID$.clear()
if 'fluid_guiding_dict_s$ID$' in globals(): fluid_guiding_dict_s$ID$.clear()
if 'fluid_vel_dict_s$ID$' in globals(): fluid_vel_dict_s$ID$.clear()

# Delete all children from objects (e.g. pdata for particles)
mantaMsg('Release solver childrens children')
for var in list(globals()):
    if var.endswith('_pp$ID$') or var.endswith('_mesh$ID$'):
        del globals()[var]

# Now delete children from solver objects
mantaMsg('Release solver children')
for var in list(globals()):
    if var.endswith('_s$ID$') or var.endswith('_sn$ID$') or var.endswith('_sm$ID$') or var.endswith('_sp$ID$') or var.endswith('_sg$ID$'):
        del globals()[var]

# Extra cleanup for multigrid and fluid guiding
mantaMsg('Release multigrid')
if 's$ID$' in globals(): releaseMG(s$ID$)
if 'sn$ID$' in globals(): releaseMG(sn$ID$)
mantaMsg('Release fluid guiding')
releaseBlurPrecomp()

# Release unreferenced memory (if there is some left, can in fact happen)
gc.collect()

# Now it is safe to delete solver objects (always need to be deleted last)
mantaMsg('Delete base solver')
if 's$ID$' in globals(): del s$ID$
mantaMsg('Delete noise solver')
if 'sn$ID$' in globals(): del sn$ID$
mantaMsg('Delete mesh solver')
if 'sm$ID$' in globals(): del sm$ID$
mantaMsg('Delete particle solver')
if 'sp$ID$' in globals(): del sp$ID$
mantaMsg('Delete guiding solver')
if 'sg$ID$' in globals(): del sg$ID$

# Release unreferenced memory (if there is some left)
gc.collect()
"#;
pub const FLUID_CACHE_HELPER: &str = r#"
def fluid_cache_get_framenr_formatted_$ID$(framenr):
    return str(framenr).zfill(4) if framenr >= 0 else str(framenr).zfill(5)
"#;
pub const FLUID_BAKE_MULTIPROCESSING: &str = r#"
def fluid_cache_multiprocessing_start_$ID$(function, framenr, file_name=None, format_data=None, format_noise=None, format_mesh=None, format_particles=None, format_guiding=None, path_data=None, path_noise=None, path_mesh=None, path_particles=None, path_guiding=None, dict=None, do_join=True, resumable=False):
    mantaMsg('Multiprocessing cache')
    if __name__ == '__main__':
        args = (framenr,)
        if file_name:
            args += (file_name,)
        if format_data:
            args += (format_data,)
        if format_noise:
            args += (format_noise,)
        if format_mesh:
            args += (format_mesh,)
        if format_particles:
            args += (format_particles,)
        if format_guiding:
            args += (format_guiding,)
        if path_data:
            args += (path_data,)
        if path_noise:
            args += (path_noise,)
        if path_mesh:
            args += (path_mesh,)
        if path_particles:
            args += (path_particles,)
        if path_guiding:
            args += (path_guiding,)
        if dict:
            args += (dict,)
        args += (resumable,)
        p$ID$ = multiprocessing.Process(target=function, args=args)
        p$ID$.start()
        if do_join:
            p$ID$.join()
"#;
pub const FLUID_BAKE_DATA: &str = r#"
def bake_fluid_process_data_$ID$(framenr, format_data, path_data):
    mantaMsg('Bake fluid data')
    
    s$ID$.frame = framenr
    s$ID$.frameLength = frameLength_s$ID$
    s$ID$.timeTotal = timeTotal_s$ID$
    
    start_time = time.time()
    if using_smoke_s$ID$:
        smoke_adaptive_step_$ID$(framenr)
    if using_liquid_s$ID$:
        liquid_adaptive_step_$ID$(framenr)
    mantaMsg('--- Step: %s seconds ---' % (time.time() - start_time))

def bake_fluid_data_$ID$(path_data, framenr, format_data):
    if not withMPBake or isWindows:
        bake_fluid_process_data_$ID$(framenr, format_data, path_data)
    else:
        fluid_cache_multiprocessing_start_$ID$(function=bake_fluid_process_data_$ID$, framenr=framenr, format_data=format_data, path_data=path_data, do_join=False)
"#;
pub const FLUID_BAKE_NOISE: &str = r#"
def bake_noise_process_$ID$(framenr, format_noise, path_noise):
    mantaMsg('Bake fluid noise')
    
    sn$ID$.frame = framenr
    sn$ID$.frameLength = frameLength_s$ID$
    sn$ID$.timeTotal = timeTotal_s$ID$
    sn$ID$.timestep = frameLength_s$ID$ # no adaptive timestep for noise
    
    smoke_step_noise_$ID$(framenr)

def bake_noise_$ID$(path_noise, framenr, format_noise):
    if not withMPBake or isWindows:
        bake_noise_process_$ID$(framenr, format_noise, path_noise)
    else:
        fluid_cache_multiprocessing_start_$ID$(function=bake_noise_process_$ID$, framenr=framenr, format_noise=format_noise, path_noise=path_noise)
"#;
pub const FLUID_BAKE_MESH: &str = r#"
def bake_mesh_process_$ID$(framenr, format_data, format_mesh, path_mesh):
    mantaMsg('Bake fluid mesh')
    
    sm$ID$.frame = framenr
    sm$ID$.frameLength = frameLength_s$ID$
    sm$ID$.timeTotal = timeTotal_s$ID$
    sm$ID$.timestep = frameLength_s$ID$ # no adaptive timestep for mesh
    
    #if using_smoke_s$ID$:
        # TODO(sebbas): Future update could include smoke mesh (vortex sheets)
    if using_liquid_s$ID$:
        liquid_step_mesh_$ID$()
        liquid_save_mesh_$ID$(path_mesh, framenr, format_mesh)
        if using_speedvectors_s$ID$:
            liquid_save_meshvel_$ID$(path_mesh, framenr, format_data)

def bake_mesh_$ID$(path_mesh, framenr, format_data, format_mesh):
    if not withMPBake or isWindows:
        bake_mesh_process_$ID$(framenr, format_data, format_mesh, path_mesh)
    else:
        fluid_cache_multiprocessing_start_$ID$(function=bake_mesh_process_$ID$, framenr=framenr, format_data=format_data, format_mesh=format_mesh, path_mesh=path_mesh)
"#;
pub const FLUID_BAKE_PARTICLES: &str = r#"
def bake_particles_process_$ID$(framenr, format_particles, path_particles, resumable):
    mantaMsg('Bake secondary particles')
    
    sp$ID$.frame = framenr
    sp$ID$.frameLength = frameLength_s$ID$
    sp$ID$.timeTotal = timeTotal_s$ID$
    sp$ID$.timestep = frameLength_s$ID$ # no adaptive timestep for particles
    
    #if using_smoke_s$ID$:
        # TODO(sebbas): Future update could include smoke particles (e.g. fire sparks)
    if using_liquid_s$ID$:
        liquid_step_particles_$ID$()
        liquid_save_particles_$ID$(path_particles, framenr, format_particles, resumable)

def bake_particles_$ID$(path_particles, framenr, format_particles, resumable):
    if not withMPBake or isWindows:
        bake_particles_process_$ID$(framenr, format_particles, path_particles, resumable)
    else:
        fluid_cache_multiprocessing_start_$ID$(function=bake_particles_process_$ID$, framenr=framenr, format_particles=format_particles, path_particles=path_particles, resumable=resumable)
"#;
pub const FLUID_BAKE_GUIDING: &str = r#"
def bake_guiding_process_$ID$(framenr, format_guiding, path_guiding, resumable):
    mantaMsg('Bake fluid guiding')
    
    # Average out velocities from multiple guiding objects at one cell
    x_guidevel_s$ID$.safeDivide(numGuides_s$ID$)
    y_guidevel_s$ID$.safeDivide(numGuides_s$ID$)
    z_guidevel_s$ID$.safeDivide(numGuides_s$ID$)
    copyRealToVec3(sourceX=x_guidevel_s$ID$, sourceY=y_guidevel_s$ID$, sourceZ=z_guidevel_s$ID$, target=guidevelC_s$ID$)
    
    mantaMsg('Extrapolating guiding velocity')
    # ensure velocities inside of guiding object, slightly add guiding vels outside of object too
    extrapolateVec3Simple(vel=guidevelC_s$ID$, phi=phiGuideIn_s$ID$, distance=6, inside=True)
    extrapolateVec3Simple(vel=guidevelC_s$ID$, phi=phiGuideIn_s$ID$, distance=3, inside=False)
    resampleVec3ToMac(source=guidevelC_s$ID$, target=guidevel_sg$ID$)
    
    fluid_save_guiding_$ID$(path_guiding, framenr, format_guiding, resumable)

def bake_guiding_$ID$(path_guiding, framenr, format_guiding, resumable):
    if not withMPBake or isWindows:
        bake_guiding_process_$ID$(framenr, format_guiding, path_guiding, resumable)
    else:
        fluid_cache_multiprocessing_start_$ID$(function=bake_guiding_process_$ID$, framenr=framenr, format_guiding=format_guiding, path_guiding=path_guiding, resumable=resumable)
"#;
pub const FLUID_FILE_IMPORT: &str = r#"
def fluid_file_import_s$ID$(dict, path, framenr, file_format, file_name=None):
    mantaMsg('Fluid file import, frame: ' + str(framenr))
    try:
        framenr = fluid_cache_get_framenr_formatted_$ID$(framenr)
        # New cache: Try to load the data from a single file
        loadCombined = 0
        if file_name is not None:
            file = os.path.join(path, file_name + '_' + framenr + file_format)
            if os.path.isfile(file):
                if file_format == '.vdb':
                    loadCombined = load(name=file, objects=list(dict.values()), worldSize=domainSize_s$ID$)
                elif file_format == '.bobj.gz' or file_format == '.obj':
                    for name, object in dict.items():
                        if os.path.isfile(file):
                            loadCombined = object.load(file)
        
        # Old cache: Try to load the data from separate files, i.e. per object with the object based load() function
        if not loadCombined:
            for name, object in dict.items():
                file = os.path.join(path, name + '_' + framenr + file_format)
                if os.path.isfile(file):
                    loadCombined = object.load(file)
        
        if not loadCombined:
            mantaMsg('Could not load file ' + str(file))
    
    except Exception as e:
        mantaMsg('Exception in Python fluid file import: ' + str(e))
        pass # Just skip file load errors for now
"#;
pub const FLUID_LOAD_GUIDING: &str = r#"
def fluid_load_guiding_$ID$(path, framenr, file_format):
    mantaMsg('Fluid load guiding, frame ' + str(framenr))
    guidevel_sg$ID$.setName('$NAME_VELOCITY_GUIDE$')
    fluid_file_import_s$ID$(dict=fluid_guiding_dict_s$ID$, path=path, framenr=framenr, file_format=file_format, file_name=file_guiding_s$ID$)
    
    copyVec3ToReal(source=guidevel_sg$ID$, targetX=x_guidevel_s$ID$, targetY=y_guidevel_s$ID$, targetZ=z_guidevel_s$ID$)
"#;
pub const FLUID_LOAD_VEL: &str = r#"
def fluid_load_vel_$ID$(path, framenr, file_format):
    mantaMsg('Fluid load vel, frame ' + str(framenr))
    guidevel_sg$ID$.setName('$NAME_VELOCITY$') # for loading data the guidevel grid will pretend to be the vel grid
    fluid_vel_dict_s$ID$ = { 'vel' : guidevel_sg$ID$ }
    fluid_file_import_s$ID$(dict=fluid_vel_dict_s$ID$, path=path, framenr=framenr, file_format=file_format, file_name=file_data_s$ID$)
"#;
pub const FLUID_FILE_EXPORT: &str = r#"
def fluid_file_export_s$ID$(framenr, file_format, path, dict, file_name=None, mode_override=True, skip_subframes=True, clipGrid=None):
    if skip_subframes and ((timePerFrame_s$ID$ + dt0_s$ID$) < frameLength_s$ID$):
        return
    mantaMsg('Fluid file export, frame: ' + str(framenr))
    try:
        framenr = fluid_cache_get_framenr_formatted_$ID$(framenr)
        if not os.path.exists(path):
            os.makedirs(path)
        
        # New cache: Try to save the data to a single file
        saveCombined = 0
        if file_name is not None:
            file = os.path.join(path, file_name + '_' + framenr + file_format)
            if not os.path.isfile(file) or mode_override:
                if file_format == '.vdb':
                    saveCombined = save(name=file, objects=list(dict.values()), worldSize=domainSize_s$ID$, skipDeletedParts=True, compression=vdbCompression_s$ID$, precision=vdbPrecision_s$ID$, clip=vdbClip_s$ID$, clipGrid=clipGrid, meta=True)
                elif file_format == '.bobj.gz' or file_format == '.obj':
                    for name, object in dict.items():
                        if not os.path.isfile(file) or mode_override:
                            saveCombined = object.save(file)
        
        # Old cache: Try to save the data to separate files, i.e. per object with the object based save() function
        if not saveCombined:
            for name, object in dict.items():
                file = os.path.join(path, name + '_' + framenr + file_format)
                if not os.path.isfile(file) or mode_override: object.save(file)
    
    except Exception as e:
        mantaMsg('Exception in Python fluid file export: ' + str(e))
        pass # Just skip file save errors for now
"#;
pub const FLUID_SAVE_GUIDING: &str = r#"
def fluid_save_guiding_$ID$(path, framenr, file_format, resumable):
    mantaMsg('Fluid save guiding, frame ' + str(framenr))
    dict = fluid_guiding_dict_s$ID$
    if not withMPSave or isWindows:
        fluid_file_export_s$ID$(dict=dict, framenr=framenr, file_format=file_format, path=path, file_name=file_guiding_s$ID$)
    else:
        fluid_cache_multiprocessing_start_$ID$(function=fluid_file_export_s$ID$, file_name=file_guiding_s$ID$, framenr=framenr, format_data=file_format, path_data=path, dict=dict, do_join=False)
"#;
pub const FLUID_STANDALONE: &str = r#"
gui = None
if (GUI):
    gui=Gui()
    gui.show()
    gui.pause()

cache_resumable       = $CACHE_RESUMABLE$
cache_dir             = '$CACHE_DIR$'
file_format_data      = '$CACHE_DATA_FORMAT$'
file_format_mesh      = '$CACHE_MESH_FORMAT$'

# How many frame to load from cache
from_cache_count = 100

loop_count = 0
while current_frame_s$ID$ <= end_frame_s$ID$:
    
    # Load already simulated data from cache:
    if loop_count < from_cache_count:
        load_data(current_frame_s$ID$, cache_resumable)
    
    # Otherwise simulate new data
    else:
        while(s$ID$.frame <= current_frame_s$ID$):
            if using_adaptTime_s$ID$:
                fluid_adapt_time_step_$ID$()
            step(current_frame_s$ID$)
    
    current_frame_s$ID$ += 1
    loop_count += 1
    
    if gui:
        gui.pause()
"#;
pub const HEADER_LIBRARIES: &str = r#"
######################################################################
## LIBRARIES
######################################################################
"#;
pub const HEADER_MAIN: &str = r#"
######################################################################
## MAIN
######################################################################
"#;
pub const HEADER_PREPOST: &str = r#"
######################################################################
## PRE/POST STEPS
######################################################################
"#;
pub const HEADER_STEPS: &str = r#"
######################################################################
## STEPS
######################################################################
"#;
pub const HEADER_IMPORT: &str = r#"
######################################################################
## IMPORT
######################################################################
"#;
pub const HEADER_GRIDS: &str = r#"
######################################################################
## GRIDS
######################################################################
"#;
pub const HEADER_SOLVERS: &str = r#"
######################################################################
## SOLVERS
######################################################################
"#;
pub const HEADER_VARIABLES: &str = r#"
######################################################################
## VARIABLES
######################################################################
"#;
pub const HEADER_TIME: &str = r#"
######################################################################
## ADAPTIVE TIME
######################################################################
"#;
pub const HEADER_GRIDINIT: &str = r#"
######################################################################
## DOMAIN INIT
######################################################################
"#;
pub const FRAGMENTS: &[(&str,&str)] = &[("manta_import",MANTA_IMPORT), ("manta_debuglevel",MANTA_DEBUGLEVEL), ("fluid_solver",FLUID_SOLVER), ("fluid_solver_noise",FLUID_SOLVER_NOISE), ("fluid_solver_mesh",FLUID_SOLVER_MESH), ("fluid_solver_particles",FLUID_SOLVER_PARTICLES), ("fluid_solver_guiding",FLUID_SOLVER_GUIDING), ("fluid_solver_viscosity",FLUID_SOLVER_VISCOSITY), ("fluid_variables",FLUID_VARIABLES), ("fluid_variables_noise",FLUID_VARIABLES_NOISE), ("fluid_variables_mesh",FLUID_VARIABLES_MESH), ("fluid_variables_particles",FLUID_VARIABLES_PARTICLES), ("fluid_variables_guiding",FLUID_VARIABLES_GUIDING), ("fluid_variables_viscosity",FLUID_VARIABLES_VISCOSITY), ("fluid_with_obstacle",FLUID_WITH_OBSTACLE), ("fluid_with_guiding",FLUID_WITH_GUIDING), ("fluid_with_fractions",FLUID_WITH_FRACTIONS), ("fluid_with_invel",FLUID_WITH_INVEL), ("fluid_with_outflow",FLUID_WITH_OUTFLOW), ("fluid_with_sndparts",FLUID_WITH_SNDPARTS), ("fluid_time_stepping",FLUID_TIME_STEPPING), ("fluid_adapt_time_step",FLUID_ADAPT_TIME_STEP), ("fluid_alloc",FLUID_ALLOC), ("fluid_alloc_obstacle",FLUID_ALLOC_OBSTACLE), ("fluid_alloc_guiding",FLUID_ALLOC_GUIDING), ("fluid_alloc_fractions",FLUID_ALLOC_FRACTIONS), ("fluid_alloc_invel",FLUID_ALLOC_INVEL), ("fluid_alloc_outflow",FLUID_ALLOC_OUTFLOW), ("fluid_pre_step",FLUID_PRE_STEP), ("fluid_post_step",FLUID_POST_STEP), ("fluid_delete_all",FLUID_DELETE_ALL), ("fluid_cache_helper",FLUID_CACHE_HELPER), ("fluid_bake_multiprocessing",FLUID_BAKE_MULTIPROCESSING), ("fluid_bake_data",FLUID_BAKE_DATA), ("fluid_bake_noise",FLUID_BAKE_NOISE), ("fluid_bake_mesh",FLUID_BAKE_MESH), ("fluid_bake_particles",FLUID_BAKE_PARTICLES), ("fluid_bake_guiding",FLUID_BAKE_GUIDING), ("fluid_file_import",FLUID_FILE_IMPORT), ("fluid_load_guiding",FLUID_LOAD_GUIDING), ("fluid_load_vel",FLUID_LOAD_VEL), ("fluid_file_export",FLUID_FILE_EXPORT), ("fluid_save_guiding",FLUID_SAVE_GUIDING), ("fluid_standalone",FLUID_STANDALONE), ("header_libraries",HEADER_LIBRARIES), ("header_main",HEADER_MAIN), ("header_prepost",HEADER_PREPOST), ("header_steps",HEADER_STEPS), ("header_import",HEADER_IMPORT), ("header_grids",HEADER_GRIDS), ("header_solvers",HEADER_SOLVERS), ("header_variables",HEADER_VARIABLES), ("header_time",HEADER_TIME), ("header_gridinit",HEADER_GRIDINIT)];

pub fn fragment(name:&str)->Option<&'static str>{FRAGMENTS.iter().find(|(n,_)|*n==name).map(|(_,s)|*s)}
/// Placeholder names `$NAME$` in order of first appearance.
pub fn placeholders(template:&str)->Vec<String>{let mut out:Vec<String>=Vec::new();let b=template.as_bytes();let mut i=0;while i<b.len(){if b[i]==b'$'{if let Some(j)=template[i+1..].find('$'){let n=&template[i+1..i+1+j];if !n.is_empty()&&n.chars().all(|c|c.is_ascii_uppercase()||c.is_ascii_digit()||c=='_')&&!out.iter().any(|x|x==n){out.push(n.to_string());}i+=j+2;continue;}}i+=1;}out}
/// Substitute `$NAME$` from map; unknown names become empty (RNA-map behaviour).
pub fn substitute(template:&str,map:&HashMap<String,String>)->String{let mut out=String::new();for line in template.lines(){let mut rest=line;while let Some(a)=rest.find('$'){out.push_str(&rest[..a]);let tail=&rest[a+1..];match tail.find('$'){Some(b)=>{let n=&tail[..b];out.push_str(map.get(n).map(|s|s.as_str()).unwrap_or(""));rest=&tail[b+1..];}None=>{out.push('$');rest=tail;}}}out.push_str(rest);out.push('\n');}out}
pub fn assemble(names:&[&str],map:&HashMap<String,String>)->String{let mut s=String::new();for n in names{if let Some(f)=fragment(n){s.push_str(&substitute(f,map));}}s}
#[cfg(test)] mod tests{use super::*;#[test]fn t(){assert!(!FRAGMENTS.is_empty());let mut m=HashMap::new();m.insert("ID".to_string(),"7".to_string());assert!(assemble(&[FRAGMENTS[0].0],&m).len()>0);assert!(placeholders("$ID$ x $RESX$ $ID$")==vec!["ID".to_string(),"RESX".to_string()]);}}
