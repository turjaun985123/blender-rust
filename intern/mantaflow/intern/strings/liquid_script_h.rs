//! Liquid Python script fragments (variables, alloc, step, load/save, standalone).
//! Write-only conversion; not built or tested (standing order).
pub const ORIGINAL_PATH: &str = "intern/mantaflow/intern/strings/liquid_script.h";
pub const ORIGINAL_LINES: u32 = 514;
pub const STATUS: &str = "written";
use std::collections::HashMap;
pub const LIQUID_VARIABLES: &str = r#"
mantaMsg('Liquid variables')
narrowBandWidth_s$ID$         = 3
combineBandWidth_s$ID$        = narrowBandWidth_s$ID$ - 1
adjustedNarrowBandWidth_s$ID$ = $PARTICLE_BAND_WIDTH$ # only used in adjustNumber to control band width
particleNumber_s$ID$   = $PARTICLE_NUMBER$
minParticles_s$ID$     = $PARTICLE_MINIMUM$
maxParticles_s$ID$     = $PARTICLE_MAXIMUM$
radiusFactor_s$ID$     = $PARTICLE_RADIUS$
using_mesh_s$ID$       = $USING_MESH$
using_final_mesh_s$ID$ = $USING_IMPROVED_MESH$
using_fractions_s$ID$  = $USING_FRACTIONS$
using_apic_s$ID$       = $USING_APIC$
using_viscosity_s$ID$  = $USING_VISCOSITY$
fracThreshold_s$ID$    = $FRACTIONS_THRESHOLD$
fracDistance_s$ID$     = $FRACTIONS_DISTANCE$
flipRatio_s$ID$        = $FLIP_RATIO$
concaveUpper_s$ID$     = $MESH_CONCAVE_UPPER$
concaveLower_s$ID$     = $MESH_CONCAVE_LOWER$
meshRadiusFactor_s$ID$ = $MESH_PARTICLE_RADIUS$
smoothenPos_s$ID$      = $MESH_SMOOTHEN_POS$
smoothenNeg_s$ID$      = $MESH_SMOOTHEN_NEG$
randomness_s$ID$       = $PARTICLE_RANDOMNESS$
surfaceTension_s$ID$   = $LIQUID_SURFACE_TENSION$
maxSysParticles_s$ID$  = $PP_PARTICLE_MAXIMUM$
viscosityValue_s$ID$   = $VISCOSITY_VALUE$
"#;
pub const LIQUID_VARIABLES_PARTICLES: &str = r#"
tauMin_wc_sp$ID$ = $SNDPARTICLE_TAU_MIN_WC$
tauMax_wc_sp$ID$ = $SNDPARTICLE_TAU_MAX_WC$
tauMin_ta_sp$ID$ = $SNDPARTICLE_TAU_MIN_TA$
tauMax_ta_sp$ID$ = $SNDPARTICLE_TAU_MAX_TA$
tauMin_k_sp$ID$ = $SNDPARTICLE_TAU_MIN_K$
tauMax_k_sp$ID$ = $SNDPARTICLE_TAU_MAX_K$
k_wc_sp$ID$ = $SNDPARTICLE_K_WC$
k_ta_sp$ID$ = $SNDPARTICLE_K_TA$
k_b_sp$ID$ = $SNDPARTICLE_K_B$
k_d_sp$ID$ = $SNDPARTICLE_K_D$
lMin_sp$ID$ = $SNDPARTICLE_L_MIN$
lMax_sp$ID$ = $SNDPARTICLE_L_MAX$
c_s_sp$ID$ = 0.4   # classification constant for snd parts
c_b_sp$ID$ = 0.77  # classification constant for snd parts
pot_radius_sp$ID$ = $SNDPARTICLE_POTENTIAL_RADIUS$
update_radius_sp$ID$ = $SNDPARTICLE_UPDATE_RADIUS$
using_snd_pushout_sp$ID$ = $SNDPARTICLE_BOUNDARY_PUSHOUT$
"#;
pub const LIQUID_ALLOC: &str = r#"
mantaMsg('Liquid alloc')
phiParts_s$ID$   = s$ID$.create(LevelsetGrid, name='$NAME_PHIPARTS$')
phi_s$ID$        = s$ID$.create(LevelsetGrid, name='$NAME_PHI$')
phiTmp_s$ID$     = s$ID$.create(LevelsetGrid, name='$NAME_PHITMP$')
velOld_s$ID$     = s$ID$.create(MACGrid, name='$NAME_VELOLD$')
velParts_s$ID$   = s$ID$.create(MACGrid, name='$NAME_VELPARTS$')
mapWeights_s$ID$ = s$ID$.create(MACGrid, name='$NAME_MAPWEIGHTS$')
fractions_s$ID$  = None # allocated dynamically
curvature_s$ID$  = None

pp_s$ID$         = s$ID$.create(BasicParticleSystem, name='$NAME_PARTS$')
pVel_pp$ID$      = pp_s$ID$.create(PdataVec3, name='$NAME_PARTSVELOCITY$')

pCx_pp$ID$       = None
pCy_pp$ID$       = None
pCz_pp$ID$       = None
if using_apic_s$ID$:
    pCx_pp$ID$   = pp_s$ID$.create(PdataVec3)
    pCy_pp$ID$   = pp_s$ID$.create(PdataVec3)
    pCz_pp$ID$   = pp_s$ID$.create(PdataVec3)

# Acceleration data for particle nbs
pindex_s$ID$     = s$ID$.create(ParticleIndexSystem, name='$NAME_PINDEX$')
gpi_s$ID$        = s$ID$.create(IntGrid, name='$NAME_GPI$')

# Keep track of important objects in dict to load them later on
liquid_data_dict_final_s$ID$ = { 'pVel' : pVel_pp$ID$, 'pp' : pp_s$ID$ }
liquid_data_dict_resume_s$ID$ = { 'phiParts' : phiParts_s$ID$, 'phi' : phi_s$ID$, 'phiTmp' : phiTmp_s$ID$ }
"#;
pub const LIQUID_ALLOC_MESH: &str = r#"
mantaMsg('Liquid alloc mesh')
phiParts_sm$ID$ = sm$ID$.create(LevelsetGrid, name='$NAME_PHIPARTS_MESH$')
phi_sm$ID$      = sm$ID$.create(LevelsetGrid, name='$NAME_PHI_MESH$')
pp_sm$ID$       = sm$ID$.create(BasicParticleSystem, name='$NAME_PP_MESH$')
flags_sm$ID$    = sm$ID$.create(FlagGrid, name='$NAME_FLAGS_MESH$')
mesh_sm$ID$     = sm$ID$.create(Mesh, name='$NAME_MESH$')

if using_speedvectors_s$ID$:
    mVel_mesh$ID$ = mesh_sm$ID$.create(MdataVec3, name='$NAME_VELOCITYVEC_MESH$')
    vel_sm$ID$    = sm$ID$.create(MACGrid, name='$NAME_VELOCITY_MESH$')

# Acceleration data for particle nbs
pindex_sm$ID$  = sm$ID$.create(ParticleIndexSystem, name='$NAME_PINDEX_MESH$')
gpi_sm$ID$     = sm$ID$.create(IntGrid, name='$NAME_GPI_MESH$')

# Set some initial values
phiParts_sm$ID$.setConst(9999)
phi_sm$ID$.setConst(9999)

# Keep track of important objects in dict to load them later on
liquid_mesh_dict_s$ID$ = { 'lMesh' : mesh_sm$ID$ }

if using_speedvectors_s$ID$:
    liquid_meshvel_dict_s$ID$ = { 'lVelMesh' : mVel_mesh$ID$ }
"#;
pub const LIQUID_ALLOC_VISCOSITY: &str = r#"
# Viscosity grids
volumes_s$ID$   = sv$ID$.create(RealGrid)
viscosity_s$ID$ = s$ID$.create(RealGrid)
viscosity_s$ID$.setConst(viscosityValue_s$ID$)
"#;
pub const LIQUID_ALLOC_CURVATURE: &str = r#"
mantaMsg('Liquid alloc curvature')
curvature_s$ID$  = s$ID$.create(RealGrid, name='$NAME_CURVATURE$')
"#;
pub const LIQUID_ALLOC_PARTICLES: &str = r#"
ppSnd_sp$ID$         = sp$ID$.create(BasicParticleSystem, name='$NAME_PARTS_PARTICLES$')
pVelSnd_pp$ID$       = ppSnd_sp$ID$.create(PdataVec3, name='$NAME_PARTSVEL_PARTICLES$')
pForceSnd_pp$ID$     = ppSnd_sp$ID$.create(PdataVec3, name='$NAME_PARTSFORCE_PARTICLES$')
pLifeSnd_pp$ID$      = ppSnd_sp$ID$.create(PdataReal, name='$NAME_PARTSLIFE_PARTICLES$')
vel_sp$ID$           = sp$ID$.create(MACGrid, name='$NAME_VELOCITY_PARTICLES$')
flags_sp$ID$         = sp$ID$.create(FlagGrid, name='$NAME_FLAGS_PARTICLES$')
phi_sp$ID$           = sp$ID$.create(LevelsetGrid, name='$NAME_PHI_PARTICLES$')
phiObs_sp$ID$        = sp$ID$.create(LevelsetGrid, name='$NAME_PHIOBS_PARTICLES$')
phiOut_sp$ID$        = sp$ID$.create(LevelsetGrid, name='$NAME_PHIOUT_PARTICLES$')
normal_sp$ID$        = sp$ID$.create(VecGrid, name='$NAME_NORMAL_PARTICLES$')
neighborRatio_sp$ID$ = sp$ID$.create(RealGrid, name='$NAME_NEIGHBORRATIO_PARTICLES$')
trappedAir_sp$ID$    = sp$ID$.create(RealGrid, name='$NAME_TRAPPEDAIR_PARTICLES$')
waveCrest_sp$ID$     = sp$ID$.create(RealGrid, name='$NAME_WAVECREST_PARTICLES$')
kineticEnergy_sp$ID$ = sp$ID$.create(RealGrid, name='$NAME_KINETICENERGY_PARTICLES$')

# Set some initial values
phi_sp$ID$.setConst(9999)
phiObs_sp$ID$.setConst(9999)
phiOut_sp$ID$.setConst(9999)

# Keep track of important objects in dict to load them later on
liquid_particles_dict_final_s$ID$  = { 'pVelSnd' : pVelSnd_pp$ID$, 'pLifeSnd' : pLifeSnd_pp$ID$, 'ppSnd' : ppSnd_sp$ID$ }
liquid_particles_dict_resume_s$ID$ = { 'trappedAir' : trappedAir_sp$ID$, 'waveCrest' : waveCrest_sp$ID$, 'kineticEnergy' : kineticEnergy_sp$ID$ }
"#;
pub const LIQUID_INIT_PHI: &str = r#"
# Prepare domain
phi_s$ID$.initFromFlags(flags_s$ID$)
phiIn_s$ID$.initFromFlags(flags_s$ID$)
"#;
pub const LIQUID_ADAPTIVE_STEP: &str = r#"
def liquid_adaptive_step_$ID$(framenr):
    mantaMsg('Manta step, frame ' + str(framenr))
    s$ID$.frame = framenr
    
    fluid_pre_step_$ID$()
    
    flags_s$ID$.initDomain(boundaryWidth=1 if using_fractions_s$ID$ else 0, phiWalls=phiObs_s$ID$, outflow=boundConditions_s$ID$)
    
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
        phiObs_s$ID$.floodFill(boundaryWidth=2 if using_fractions_s$ID$ else 1)
        extrapolateLsSimple(phi=phiObs_s$ID$, distance=6, inside=True)
        extrapolateLsSimple(phi=phiObs_s$ID$, distance=3)
    
    mantaMsg('Initializing fluid levelset')
    phiIn_s$ID$.join(phiSIn_s$ID$) # Join static flow map
    extrapolateLsSimple(phi=phiIn_s$ID$, distance=6, inside=True)
    extrapolateLsSimple(phi=phiIn_s$ID$, distance=3)
    phi_s$ID$.join(phiIn_s$ID$)
    
    if using_outflow_s$ID$:
        phiOutIn_s$ID$.join(phiOutSIn_s$ID$) # Join static outflow map
        phiOut_s$ID$.join(phiOutIn_s$ID$)
    
    if using_fractions_s$ID$:
        updateFractions(flags=flags_s$ID$, phiObs=phiObs_s$ID$, fractions=fractions_s$ID$, boundaryWidth=boundaryWidth_s$ID$, fracThreshold=fracThreshold_s$ID$)
    setObstacleFlags(flags=flags_s$ID$, phiObs=phiObs_s$ID$, phiOut=phiOut_s$ID$, fractions=fractions_s$ID$, phiIn=phiIn_s$ID$)
    
    if using_obstacle_s$ID$:
        # TODO(sebbas): Enable flags check again, currently produces unstable particle behavior
        phi_s$ID$.subtract(o=phiObsIn_s$ID$) #, flags=flags_s$ID$, subtractType=FlagObstacle)
    
    # add initial velocity: set invel as source grid to ensure const vels in inflow region, sampling makes use of this
    if using_invel_s$ID$:
        extrapolateVec3Simple(vel=invelC_s$ID$, phi=phiIn_s$ID$, distance=6, inside=True)
        # Using cell centered invels, a false isMAC flag ensures correct interpolation
        pVel_pp$ID$.setSource(grid=invelC_s$ID$, isMAC=False)
    # reset pvel grid source before sampling new particles - ensures that new particles are initialized with 0 velocity
    else:
        pVel_pp$ID$.setSource(grid=None, isMAC=False)
    
    pp_s$ID$.maxParticles = maxSysParticles_s$ID$ # remember, 0 means no particle cap
    sampleLevelsetWithParticles(phi=phiIn_s$ID$, flags=flags_s$ID$, parts=pp_s$ID$, discretization=particleNumber_s$ID$, randomness=randomness_s$ID$)
    flags_s$ID$.updateFromLevelset(phi_s$ID$)
    
    mantaMsg('Liquid step / s$ID$.frame: ' + str(s$ID$.frame))
    liquid_step_$ID$()
    
    s$ID$.step()
    
    fluid_post_step_$ID$()
"#;
pub const LIQUID_STEP: &str = r#"
def liquid_step_$ID$():
    mantaMsg('Liquid step')
    
    mantaMsg('Advecting particles')
    pp_s$ID$.advectInGrid(flags=flags_s$ID$, vel=vel_s$ID$, integrationMode=IntRK4, deleteInObstacle=deleteInObstacle_s$ID$, stopInObstacle=False, skipNew=True)
    
    mantaMsg('Pushing particles out of obstacles')
    if using_obstacle_s$ID$ and using_fractions_s$ID$ and fracDistance_s$ID$ > 0:
        # Optional: Increase distance between fluid and obstacles (only obstacles, not borders)
        pushOutofObs(parts=pp_s$ID$, flags=flags_s$ID$, phiObs=phiObsIn_s$ID$, thresh=fracDistance_s$ID$)
    pushOutofObs(parts=pp_s$ID$, flags=flags_s$ID$, phiObs=phiObs_s$ID$)
    
    # save original states for later (used during mesh / secondary particle creation)
    # but only save the state at the beginning of an adaptive frame
    if not s$ID$.timePerFrame:
        phiTmp_s$ID$.copyFrom(phi_s$ID$)
        velTmp_s$ID$.copyFrom(vel_s$ID$)
    
    mantaMsg('Advecting phi')
    advectSemiLagrange(flags=flags_s$ID$, vel=vel_s$ID$, grid=phi_s$ID$, order=1) # first order is usually enough
    mantaMsg('Advecting velocity')
    advectSemiLagrange(flags=flags_s$ID$, vel=vel_s$ID$, grid=vel_s$ID$, order=2)
    
    # create level set of particles
    gridParticleIndex(parts=pp_s$ID$, flags=flags_s$ID$, indexSys=pindex_s$ID$, index=gpi_s$ID$)
    unionParticleLevelset(parts=pp_s$ID$, indexSys=pindex_s$ID$, flags=flags_s$ID$, index=gpi_s$ID$, phi=phiParts_s$ID$, radiusFactor=radiusFactor_s$ID$)
    
    # combine level set of particles with grid level set
    phi_s$ID$.addConst(1.) # shrink slightly
    phi_s$ID$.join(phiParts_s$ID$)
    extrapolateLsSimple(phi=phi_s$ID$, distance=narrowBandWidth_s$ID$+2, inside=True)
    extrapolateLsSimple(phi=phi_s$ID$, distance=3)
    phi_s$ID$.setBoundNeumann(0) # make sure no particles are placed at outer boundary
    
    if not domainClosed_s$ID$ or using_outflow_s$ID$:
        resetOutflow(flags=flags_s$ID$, phi=phi_s$ID$, parts=pp_s$ID$, index=gpi_s$ID$, indexSys=pindex_s$ID$)
    flags_s$ID$.updateFromLevelset(phi_s$ID$)
    
    # combine particle velocities with advected grid velocities
    if using_apic_s$ID$:
        apicMapPartsToMAC(flags=flags_s$ID$, vel=vel_s$ID$, parts=pp_s$ID$, partVel=pVel_pp$ID$, cpx=pCx_pp$ID$, cpy=pCy_pp$ID$, cpz=pCz_pp$ID$)
    else:
        mapPartsToMAC(vel=velParts_s$ID$, flags=flags_s$ID$, velOld=velOld_s$ID$, parts=pp_s$ID$, partVel=pVel_pp$ID$, weight=mapWeights_s$ID$)
    
    extrapolateMACFromWeight(vel=velParts_s$ID$, distance=2, weight=mapWeights_s$ID$)
    combineGridVel(vel=velParts_s$ID$, weight=mapWeights_s$ID$, combineVel=vel_s$ID$, phi=phi_s$ID$, narrowBand=combineBandWidth_s$ID$, thresh=0)
    velOld_s$ID$.copyFrom(vel_s$ID$)
    
    # forces & pressure solve
    addGravity(flags=flags_s$ID$, vel=vel_s$ID$, gravity=gravity_s$ID$, scale=False)
    
    mantaMsg('Adding external forces')
    addForceField(flags=flags_s$ID$, vel=vel_s$ID$, force=forces_s$ID$)
    
    extrapolateMACSimple(flags=flags_s$ID$, vel=vel_s$ID$, distance=2, intoObs=True if using_fractions_s$ID$ else False)
    
    # vel diffusion / viscosity!
    if using_diffusion_s$ID$:
        mantaMsg('Viscosity')
        # diffusion param for solve = const * dt / dx^2
        alphaV = kinViscosity_s$ID$ * s$ID$.timestep * float(res_s$ID$*res_s$ID$)
        setWallBcs(flags=flags_s$ID$, vel=vel_s$ID$, obvel=None if using_fractions_s$ID$ else obvel_s$ID$, phiObs=phiObs_s$ID$, fractions=fractions_s$ID$)
        cgSolveDiffusion(flags_s$ID$, vel_s$ID$, alphaV)
        
        mantaMsg('Curvature')
        getLaplacian(laplacian=curvature_s$ID$, grid=phi_s$ID$)
        curvature_s$ID$.clamp(-1.0, 1.0)
    
    setWallBcs(flags=flags_s$ID$, vel=vel_s$ID$, obvel=None if using_fractions_s$ID$ else obvel_s$ID$, phiObs=phiObs_s$ID$, fractions=fractions_s$ID$)
    if using_viscosity_s$ID$:
        viscosity_s$ID$.setConst(viscosityValue_s$ID$)
        applyViscosity(flags=flags_s$ID$, phi=phi_s$ID$, vel=vel_s$ID$, volumes=volumes_s$ID$, viscosity=viscosity_s$ID$)
    
    setWallBcs(flags=flags_s$ID$, vel=vel_s$ID$, obvel=None if using_fractions_s$ID$ else obvel_s$ID$, phiObs=phiObs_s$ID$, fractions=fractions_s$ID$)
    if using_guiding_s$ID$:
        mantaMsg('Guiding and pressure')
        PD_fluid_guiding(vel=vel_s$ID$, velT=velT_s$ID$, flags=flags_s$ID$, phi=phi_s$ID$, curv=curvature_s$ID$, surfTens=surfaceTension_s$ID$, fractions=fractions_s$ID$, weight=weightGuide_s$ID$, blurRadius=beta_sg$ID$, pressure=pressure_s$ID$, tau=tau_sg$ID$, sigma=sigma_sg$ID$, theta=theta_sg$ID$, zeroPressureFixing=domainClosed_s$ID$)
    else:
        mantaMsg('Pressure')
        solvePressure(flags=flags_s$ID$, vel=vel_s$ID$, pressure=pressure_s$ID$, curv=curvature_s$ID$, surfTens=surfaceTension_s$ID$, fractions=fractions_s$ID$, obvel=obvel_s$ID$ if using_fractions_s$ID$ else None, zeroPressureFixing=domainClosed_s$ID$)
    
    extrapolateMACSimple(flags=flags_s$ID$, vel=vel_s$ID$, distance=4, intoObs=True if using_fractions_s$ID$ else False)
    setWallBcs(flags=flags_s$ID$, vel=vel_s$ID$, obvel=None if using_fractions_s$ID$ else obvel_s$ID$, phiObs=phiObs_s$ID$, fractions=fractions_s$ID$)
    
    if not using_fractions_s$ID$:
        extrapolateMACSimple(flags=flags_s$ID$, vel=vel_s$ID$)
    
    # set source grids for resampling, used in adjustNumber!
    pVel_pp$ID$.setSource(grid=vel_s$ID$, isMAC=True)
    adjustNumber(parts=pp_s$ID$, vel=vel_s$ID$, flags=flags_s$ID$, minParticles=minParticles_s$ID$, maxParticles=maxParticles_s$ID$, phi=phi_s$ID$, exclude=phiObs_s$ID$, radiusFactor=radiusFactor_s$ID$, narrowBand=adjustedNarrowBandWidth_s$ID$)
    
    if using_apic_s$ID$:
        apicMapMACGridToParts(partVel=pVel_pp$ID$, cpx=pCx_pp$ID$, cpy=pCy_pp$ID$, cpz=pCz_pp$ID$, parts=pp_s$ID$, vel=vel_s$ID$, flags=flags_s$ID$)
    else:
        flipVelocityUpdate(vel=vel_s$ID$, velOld=velOld_s$ID$, flags=flags_s$ID$, parts=pp_s$ID$, partVel=pVel_pp$ID$, flipRatio=flipRatio_s$ID$)
"#;
pub const LIQUID_STEP_MESH: &str = r#"
def liquid_step_mesh_$ID$():
    mantaMsg('Liquid step mesh')
    
    # no upres: just use the loaded grids
    if upres_sm$ID$ <= 1:
        phi_sm$ID$.copyFrom(phi_s$ID$)
    
    # with upres: recreate grids
    else:
        interpolateGrid(target=phi_sm$ID$, source=phi_s$ID$)
    
    # create surface
    pp_sm$ID$.readParticles(pp_s$ID$)
    gridParticleIndex(parts=pp_sm$ID$, flags=flags_sm$ID$, indexSys=pindex_sm$ID$, index=gpi_sm$ID$)
    
    if using_final_mesh_s$ID$:
        mantaMsg('Liquid using improved particle levelset')
        improvedParticleLevelset(pp_sm$ID$, pindex_sm$ID$, flags_sm$ID$, gpi_sm$ID$, phiParts_sm$ID$, meshRadiusFactor_s$ID$, smoothenPos_s$ID$, smoothenNeg_s$ID$, concaveLower_s$ID$, concaveUpper_s$ID$)
    else:
        mantaMsg('Liquid using union particle levelset')
        unionParticleLevelset(pp_sm$ID$, pindex_sm$ID$, flags_sm$ID$, gpi_sm$ID$, phiParts_sm$ID$, meshRadiusFactor_s$ID$)
    
    phi_sm$ID$.addConst(1.) # shrink slightly
    phi_sm$ID$.join(phiParts_sm$ID$)
    extrapolateLsSimple(phi=phi_sm$ID$, distance=narrowBandWidth_s$ID$+2, inside=True)
    extrapolateLsSimple(phi=phi_sm$ID$, distance=3)
    phi_sm$ID$.setBoundNeumann(0) # make sure no particles are placed at outer boundary
    
    # Vert vel vector needs to pull data from vel grid with correct dim
    if using_speedvectors_s$ID$:
        interpolateMACGrid(target=vel_sm$ID$, source=vel_s$ID$)
        mVel_mesh$ID$.setSource(grid=vel_sm$ID$, isMAC=True)
    
    # Set 0.5 boundary at walls + account for extra wall thickness in fractions mode + account for grid scaling:
    # E.g. at upres=1 we expect 1 cell border (or 2 with fractions), at upres=2 we expect 2 cell border (or 4 with fractions), etc.
    # Use -1 since setBound() starts counting at 0 (and additional -1 for fractions to account for solid/fluid interface cells)
    phi_sm$ID$.setBound(value=0.5, boundaryWidth=(upres_sm$ID$*2)-2 if using_fractions_s$ID$ else upres_sm$ID$-1)
    phi_sm$ID$.createMesh(mesh_sm$ID$)
"#;
pub const LIQUID_STEP_PARTICLES: &str = r#"
def liquid_step_particles_$ID$():
    mantaMsg('Secondary particles step')
    
    # no upres: just use the loaded grids
    if upres_sp$ID$ <= 1:
        vel_sp$ID$.copyFrom(velTmp_s$ID$)
        phiObs_sp$ID$.copyFrom(phiObs_s$ID$)
        phi_sp$ID$.copyFrom(phiTmp_s$ID$)
        phiOut_sp$ID$.copyFrom(phiOut_s$ID$)
    
    # with upres: recreate grids
    else:
        # create highres grids by interpolation
        interpolateMACGrid(target=vel_sp$ID$, source=velTmp_s$ID$)
        interpolateGrid(target=phiObs_sp$ID$, source=phiObs_s$ID$)
        interpolateGrid(target=phi_sp$ID$, source=phiTmp_s$ID$)
        interpolateGrid(target=phiOut_sp$ID$, source=phiOut_s$ID$)
    
    # phiIn not needed, bwidth to 0 because we are omitting flags.initDomain()
    setObstacleFlags(flags=flags_sp$ID$, phiObs=phiObs_sp$ID$, phiOut=phiOut_sp$ID$, phiIn=None, boundaryWidth=0)
    flags_sp$ID$.updateFromLevelset(levelset=phi_sp$ID$)
    
    # Actual secondary particle simulation
    flipComputeSecondaryParticlePotentials(potTA=trappedAir_sp$ID$, potWC=waveCrest_sp$ID$, potKE=kineticEnergy_sp$ID$, neighborRatio=neighborRatio_sp$ID$, flags=flags_sp$ID$, v=vel_sp$ID$, normal=normal_sp$ID$, phi=phi_sp$ID$, radius=pot_radius_sp$ID$, tauMinTA=tauMin_ta_sp$ID$, tauMaxTA=tauMax_ta_sp$ID$, tauMinWC=tauMin_wc_sp$ID$, tauMaxWC=tauMax_wc_sp$ID$, tauMinKE=tauMin_k_sp$ID$, tauMaxKE=tauMax_k_sp$ID$, scaleFromManta=ratioMetersToRes_s$ID$)
    flipSampleSecondaryParticles(mode='single', flags=flags_sp$ID$, v=vel_sp$ID$, pts_sec=ppSnd_sp$ID$, v_sec=pVelSnd_pp$ID$, l_sec=pLifeSnd_pp$ID$, lMin=lMin_sp$ID$, lMax=lMax_sp$ID$, potTA=trappedAir_sp$ID$, potWC=waveCrest_sp$ID$, potKE=kineticEnergy_sp$ID$, neighborRatio=neighborRatio_sp$ID$, c_s=c_s_sp$ID$, c_b=c_b_sp$ID$, k_ta=k_ta_sp$ID$, k_wc=k_wc_sp$ID$)
    flipUpdateSecondaryParticles(mode='linear', pts_sec=ppSnd_sp$ID$, v_sec=pVelSnd_pp$ID$, l_sec=pLifeSnd_pp$ID$, f_sec=pForceSnd_pp$ID$, flags=flags_sp$ID$, v=vel_sp$ID$, neighborRatio=neighborRatio_sp$ID$, radius=update_radius_sp$ID$, gravity=gravity_s$ID$, scale=False, k_b=k_b_sp$ID$, k_d=k_d_sp$ID$, c_s=c_s_sp$ID$, c_b=c_b_sp$ID$)
    if using_snd_pushout_sp$ID$:
        pushOutofObs(parts=ppSnd_sp$ID$, flags=flags_sp$ID$, phiObs=phiObs_sp$ID$, shift=1.0)
    flipDeleteParticlesInObstacle(pts=ppSnd_sp$ID$, flags=flags_sp$ID$) # delete particles inside obstacle and outflow cells
    
    # Print debug information in the console
    if 0:
        debugGridInfo(flags=flags_sp$ID$, grid=trappedAir_sp$ID$, name='Trapped Air')
        debugGridInfo(flags=flags_sp$ID$, grid=waveCrest_sp$ID$, name='Wave Crest')
        debugGridInfo(flags=flags_sp$ID$, grid=kineticEnergy_sp$ID$, name='Kinetic Energy')
"#;
pub const LIQUID_LOAD_DATA: &str = r#"
def liquid_load_data_$ID$(path, framenr, file_format, resumable):
    mantaMsg('Liquid load data')
    dict = { **fluid_data_dict_final_s$ID$, **fluid_data_dict_resume_s$ID$, **liquid_data_dict_final_s$ID$, **liquid_data_dict_resume_s$ID$ } if resumable else { **fluid_data_dict_final_s$ID$, **liquid_data_dict_final_s$ID$ }
    fluid_file_import_s$ID$(dict=dict, path=path, framenr=framenr, file_format=file_format, file_name=file_data_s$ID$)
    
    copyVec3ToReal(source=vel_s$ID$, targetX=x_vel_s$ID$, targetY=y_vel_s$ID$, targetZ=z_vel_s$ID$)
"#;
pub const LIQUID_LOAD_MESH: &str = r#"
def liquid_load_mesh_$ID$(path, framenr, file_format):
    mantaMsg('Liquid load mesh')
    dict = liquid_mesh_dict_s$ID$
    fluid_file_import_s$ID$(dict=dict, path=path, framenr=framenr, file_format=file_format, file_name=file_mesh_s$ID$)

def liquid_load_meshvel_$ID$(path, framenr, file_format):
    mantaMsg('Liquid load meshvel')
    dict = liquid_meshvel_dict_s$ID$
    fluid_file_import_s$ID$(dict=dict, path=path, framenr=framenr, file_format=file_format, file_name=file_meshvel_s$ID$)
"#;
pub const LIQUID_LOAD_PARTICLES: &str = r#"
def liquid_load_particles_$ID$(path, framenr, file_format, resumable):
    mantaMsg('Liquid load particles')
    dict = { **liquid_particles_dict_final_s$ID$, **liquid_particles_dict_resume_s$ID$ } if resumable else { **liquid_particles_dict_final_s$ID$ }
    fluid_file_import_s$ID$(dict=dict, path=path, framenr=framenr, file_format=file_format, file_name=file_particles_s$ID$)
"#;
pub const LIQUID_SAVE_DATA: &str = r#"
def liquid_save_data_$ID$(path, framenr, file_format, resumable):
    mantaMsg('Liquid save data')
    dict = { **fluid_data_dict_final_s$ID$, **fluid_data_dict_resume_s$ID$, **liquid_data_dict_final_s$ID$, **liquid_data_dict_resume_s$ID$ } if resumable else { **fluid_data_dict_final_s$ID$, **liquid_data_dict_final_s$ID$ }
    if not withMPSave or isWindows:
        fluid_file_export_s$ID$(dict=dict, path=path, framenr=framenr, file_format=file_format, file_name=file_data_s$ID$)
    else:
        fluid_cache_multiprocessing_start_$ID$(function=fluid_file_export_s$ID$, file_name=file_data_s$ID$, framenr=framenr, format_data=file_format, path_data=path, dict=dict, do_join=False)
"#;
pub const LIQUID_SAVE_MESH: &str = r#"
def liquid_save_mesh_$ID$(path, framenr, file_format):
    mantaMsg('Liquid save mesh')
    dict = liquid_mesh_dict_s$ID$
    if not withMPSave or isWindows:
         fluid_file_export_s$ID$(dict=dict, path=path, framenr=framenr, file_format=file_format, file_name=file_mesh_s$ID$)
    else:
         fluid_cache_multiprocessing_start_$ID$(function=fluid_file_export_s$ID$, file_name=file_mesh_s$ID$, framenr=framenr, format_data=file_format, path_data=path, dict=dict, do_join=False)

def liquid_save_meshvel_$ID$(path, framenr, file_format):
    mantaMsg('Liquid save mesh vel')
    dict = liquid_meshvel_dict_s$ID$
    if not withMPSave or isWindows:
        fluid_file_export_s$ID$(dict=dict, path=path, framenr=framenr, file_format=file_format)
    else:
        fluid_cache_multiprocessing_start_$ID$(function=fluid_file_export_s$ID$, framenr=framenr, format_data=file_format, path_data=path, dict=dict, do_join=False)
"#;
pub const LIQUID_SAVE_PARTICLES: &str = r#"
def liquid_save_particles_$ID$(path, framenr, file_format, resumable):
    mantaMsg('Liquid save particles')
    dict = { **liquid_particles_dict_final_s$ID$, **liquid_particles_dict_resume_s$ID$ } if resumable else { **liquid_particles_dict_final_s$ID$ }
    if not withMPSave or isWindows:
        fluid_file_export_s$ID$(dict=dict, path=path, framenr=framenr, file_format=file_format, file_name=file_particles_s$ID$)
    else:
        fluid_cache_multiprocessing_start_$ID$(function=fluid_file_export_s$ID$, file_name=file_particles_s$ID$, framenr=framenr, format_data=file_format, path_data=path, dict=dict, do_join=False)
"#;
pub const LIQUID_STANDALONE: &str = r#"
# Helper function to call cache load functions
def load_data(frame, cache_resumable):
    liquid_load_data_$ID$(os.path.join(cache_dir, 'data'), frame, file_format_data, cache_resumable)
    if using_sndparts_s$ID$:
        liquid_load_particles_$ID$(os.path.join(cache_dir, 'particles'), frame, file_format_data, cache_resumable)
    if using_mesh_s$ID$:
        liquid_load_mesh_$ID$(os.path.join(cache_dir, 'mesh'), frame, file_format_mesh)
    if using_guiding_s$ID$:
        fluid_load_guiding_$ID$(os.path.join(cache_dir, 'guiding'), frame, file_format_data)

# Helper function to call step functions
def step(frame):
    liquid_adaptive_step_$ID$(frame)
    if using_mesh_s$ID$:
        liquid_step_mesh_$ID$()
    if using_sndparts_s$ID$:
        liquid_step_particles_$ID$()
"#;
pub const FRAGMENTS: &[(&str,&str)] = &[("liquid_variables",LIQUID_VARIABLES), ("liquid_variables_particles",LIQUID_VARIABLES_PARTICLES), ("liquid_alloc",LIQUID_ALLOC), ("liquid_alloc_mesh",LIQUID_ALLOC_MESH), ("liquid_alloc_viscosity",LIQUID_ALLOC_VISCOSITY), ("liquid_alloc_curvature",LIQUID_ALLOC_CURVATURE), ("liquid_alloc_particles",LIQUID_ALLOC_PARTICLES), ("liquid_init_phi",LIQUID_INIT_PHI), ("liquid_adaptive_step",LIQUID_ADAPTIVE_STEP), ("liquid_step",LIQUID_STEP), ("liquid_step_mesh",LIQUID_STEP_MESH), ("liquid_step_particles",LIQUID_STEP_PARTICLES), ("liquid_load_data",LIQUID_LOAD_DATA), ("liquid_load_mesh",LIQUID_LOAD_MESH), ("liquid_load_particles",LIQUID_LOAD_PARTICLES), ("liquid_save_data",LIQUID_SAVE_DATA), ("liquid_save_mesh",LIQUID_SAVE_MESH), ("liquid_save_particles",LIQUID_SAVE_PARTICLES), ("liquid_standalone",LIQUID_STANDALONE)];

pub fn fragment(name:&str)->Option<&'static str>{FRAGMENTS.iter().find(|(n,_)|*n==name).map(|(_,s)|*s)}
/// Placeholder names `$NAME$` in order of first appearance.
pub fn placeholders(template:&str)->Vec<String>{let mut out:Vec<String>=Vec::new();let b=template.as_bytes();let mut i=0;while i<b.len(){if b[i]==b'$'{if let Some(j)=template[i+1..].find('$'){let n=&template[i+1..i+1+j];if !n.is_empty()&&n.chars().all(|c|c.is_ascii_uppercase()||c.is_ascii_digit()||c=='_')&&!out.iter().any(|x|x==n){out.push(n.to_string());}i+=j+2;continue;}}i+=1;}out}
/// Substitute `$NAME$` from map; unknown names become empty (RNA-map behaviour).
pub fn substitute(template:&str,map:&HashMap<String,String>)->String{let mut out=String::new();for line in template.lines(){let mut rest=line;while let Some(a)=rest.find('$'){out.push_str(&rest[..a]);let tail=&rest[a+1..];match tail.find('$'){Some(b)=>{let n=&tail[..b];out.push_str(map.get(n).map(|s|s.as_str()).unwrap_or(""));rest=&tail[b+1..];}None=>{out.push('$');rest=tail;}}}out.push_str(rest);out.push('\n');}out}
pub fn assemble(names:&[&str],map:&HashMap<String,String>)->String{let mut s=String::new();for n in names{if let Some(f)=fragment(n){s.push_str(&substitute(f,map));}}s}
#[cfg(test)] mod tests{use super::*;#[test]fn t(){assert!(!FRAGMENTS.is_empty());let mut m=HashMap::new();m.insert("ID".to_string(),"7".to_string());assert!(assemble(&[FRAGMENTS[0].0],&m).len()>0);assert!(placeholders("$ID$ x $RESX$ $ID$")==vec!["ID".to_string(),"RESX".to_string()]);}}
